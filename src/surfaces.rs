//! Analytical & support-function 3D surface geometry (zero cache, zero heap).
//!
//! Convex silhouettes are computed directly without sampling 2,409-point meshes or sorting:
//! - Ellipsoid (`Sphere`, `Mickey`): exact O(1) conic projection -> single ellipse.
//! - Rounded `Cube` & `Diamond` (Lp balls): exact closed-form support function at 32 angles.
//! - `Capsule`: exact closed-form support function at 32 angles.
//! - `Cylinder`, `Cone`, `Cursor` (surfaces of revolution): 33-sample 1D profile built ONCE
//!   per shape on the stack, then scanned in pure FMA for all 32 silhouette angles & O(1)
//!   table-interpolated for all eye points (eliminating thousands of bisection iterations).

use std::f64::consts::PI;

use crate::math::{
    FOCAL_LENGTH, Quat, Vec2, Vec3, clamp, normalize3, project_point, quat_to_mat3, rotate_quat,
    signed_pow,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceType {
    Sphere,
    Mickey,
    Cursor,
    Cube,
    Capsule,
    Cylinder,
    Cone,
    Diamond,
    Trapezoid,
    Hexagon,
}

#[derive(Debug, Clone, Copy)]
pub struct SurfaceConfig {
    pub kind: SurfaceType,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub roundness: f64,
    pub morph_roundness: f64,
    pub tip_roundness: f64,
    pub base_roundness: f64,
    pub top_scale: f64,
    pub bottom_scale: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct SurfaceSample {
    pub point: Vec3,
    pub normal: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct ProjectedEllipse {
    pub cx: f64,
    pub cy: f64,
    pub rx: f64,
    pub ry: f64,
    pub rotation: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct PoseTransform {
    pub orientation: Quat,
    pub axes: [Vec3; 3],
    pub position: Vec3,
    pub perspective: f64,
}

impl PoseTransform {
    #[inline(always)]
    pub fn new(orientation: Quat, position: Vec3, perspective: f64) -> Self {
        Self {
            orientation,
            axes: quat_to_mat3(orientation),
            position,
            perspective,
        }
    }

    #[inline(always)]
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        [
            self.position[0]
                + self.axes[0][0] * p[0]
                + self.axes[1][0] * p[1]
                + self.axes[2][0] * p[2],
            self.position[1]
                + self.axes[0][1] * p[0]
                + self.axes[1][1] * p[1]
                + self.axes[2][1] * p[2],
            self.position[2]
                + self.axes[0][2] * p[0]
                + self.axes[1][2] * p[1]
                + self.axes[2][2] * p[2],
        ]
    }

    #[inline(always)]
    pub fn project_local(&self, p: Vec3) -> Vec2 {
        project_point(self.transform_point(p), self.perspective)
    }

    #[inline(always)]
    pub fn world_dir_to_local(&self, d: Vec3) -> Vec3 {
        [
            self.axes[0][0] * d[0] + self.axes[0][1] * d[1] + self.axes[0][2] * d[2],
            self.axes[1][0] * d[0] + self.axes[1][1] * d[1] + self.axes[1][2] * d[2],
            self.axes[2][0] * d[0] + self.axes[2][1] * d[1] + self.axes[2][2] * d[2],
        ]
    }
}

/// Exact analytical 2D ellipse projection of a 3D ellipsoid (ortho or perspective).
pub fn projected_ellipsoid(
    pose: &PoseTransform,
    axes_rad: Vec3,
    local_center: Vec3,
) -> Option<ProjectedEllipse> {
    let center = pose.transform_point(local_center);
    let r = pose.axes;

    if pose.perspective.abs() < 0.0001 {
        let mut cxx = 0.0;
        let mut cxy = 0.0;
        let mut cyy = 0.0;
        for i in 0..3 {
            let a2 = axes_rad[i] * axes_rad[i];
            cxx += r[i][0] * r[i][0] * a2;
            cxy += r[i][0] * r[i][1] * a2;
            cyy += r[i][1] * r[i][1] * a2;
        }
        return ellipse_from_cov(center[0], center[1], cxx, cxy, cyy);
    }

    let inv_a2 = [
        1.0 / (axes_rad[0] * axes_rad[0]),
        1.0 / (axes_rad[1] * axes_rad[1]),
        1.0 / (axes_rad[2] * axes_rad[2]),
    ];
    let mut q = [[0.0; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            q[row][col] = r[0][row] * inv_a2[0] * r[0][col]
                + r[1][row] * inv_a2[1] * r[1][col]
                + r[2][row] * inv_a2[2] * r[2][col];
        }
    }
    let fl = FOCAL_LENGTH / pose.perspective;
    let co = [-center[0], -center[1], fl - center[2]];
    let cn = [
        q[0][0] * co[0] + q[0][1] * co[1] + q[0][2] * co[2],
        q[1][0] * co[0] + q[1][1] * co[1] + q[1][2] * co[2],
        q[2][0] * co[0] + q[2][1] * co[1] + q[2][2] * co[2],
    ];
    let ct = co[0] * cn[0] + co[1] * cn[1] + co[2] * cn[2] - 1.0;
    let tl = [cn[0], cn[1], -fl * cn[2]];
    let rq = [
        [q[0][0], q[0][1], -fl * q[0][2]],
        [q[1][0], q[1][1], -fl * q[1][2]],
        [-fl * q[2][0], -fl * q[2][1], fl * fl * q[2][2]],
    ];
    let mut conic = [[0.0; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            conic[row][col] = tl[row] * tl[col] - ct * rq[row][col];
        }
    }
    let det = conic[0][0] * conic[1][1] - conic[0][1] * conic[0][1];
    if det.abs() < 1e-12 {
        return None;
    }
    let cx = -(conic[1][1] * conic[0][2] - conic[0][1] * conic[1][2]) / det;
    let cy = (conic[0][1] * conic[0][2] - conic[0][0] * conic[1][2]) / det;
    let cc = conic[2][2] + conic[0][2] * cx + conic[1][2] * cy;
    let scale = -cc;
    if scale.abs() < 1e-12 {
        return None;
    }
    let sxx = conic[0][0] / scale;
    let sxy = conic[0][1] / scale;
    let syy = conic[1][1] / scale;
    let sdet = sxx * syy - sxy * sxy;
    if sdet <= 0.0 {
        return None;
    }
    ellipse_from_cov(cx, cy, syy / sdet, -sxy / sdet, sxx / sdet)
}

#[inline(always)]
fn ellipse_from_cov(
    cx: f64,
    cy: f64,
    cxx: f64,
    cxy: f64,
    cyy: f64,
) -> Option<ProjectedEllipse> {
    let trace = cxx + cyy;
    let diff = (cxx - cyy).hypot(cxy * 2.0);
    let maj2 = (trace + diff) * 0.5;
    let min2 = (trace - diff) * 0.5;
    if maj2 <= 0.0 || min2 <= 0.0 {
        return None;
    }
    Some(ProjectedEllipse {
        cx,
        cy,
        rx: maj2.sqrt(),
        ry: min2.sqrt(),
        rotation: (cxy * 2.0).atan2(cxx - cyy) * 0.5,
    })
}

// --- Surface parameters & precomputed 1D profiles ---

const MIN_CUBE_SURFACE_POWER: f64 = 0.04;
const MAX_CONE_TIP_FRACTION: f64 = 0.24;
const MAX_CONE_BASE_FRACTION: f64 = 0.2;
const MAX_CYLINDER_EDGE_FRACTION: f64 = 0.22;

#[inline(always)]
fn clamp_roundness(r: f64) -> f64 {
    clamp(r, 0.0, 2.0)
}

#[inline(always)]
fn cube_exponent(c: &SurfaceConfig) -> f64 {
    if c.roundness <= 0.0 {
        f64::INFINITY
    } else {
        let p = MIN_CUBE_SURFACE_POWER
            + (clamp_roundness(c.roundness) * 0.5) * (1.0 - MIN_CUBE_SURFACE_POWER);
        2.0 / p
    }
}

#[inline(always)]
fn diamond_exponent(c: &SurfaceConfig) -> f64 {
    1.0 + clamp_roundness(c.roundness) * 0.5
}

#[inline(always)]
fn cubic(s: f64, c1: f64, c2: f64, e: f64, t: f64) -> f64 {
    let inv = 1.0 - t;
    inv * inv * inv * s + 3.0 * inv * inv * t * c1 + 3.0 * inv * t * t * c2 + t * t * t * e
}

#[inline(always)]
fn morph_profile(c: &SurfaceConfig, progress: f64, r_scale: f64, v_prog: f64) -> (f64, f64) {
    let amount = clamp_roundness(c.morph_roundness) * 0.5;
    if amount <= 0.0 {
        return (r_scale, v_prog);
    }
    let cp = clamp(progress, 0.0, 1.0);
    let er = (cp * PI).sin();
    let ev = (1.0 - (cp * PI).cos()) * 0.5;
    (r_scale + (er - r_scale) * amount, v_prog + (ev - v_prog) * amount)
}

#[inline(always)]
fn cylinder_profile_at(c: &SurfaceConfig, progress: f64) -> (f64, f64) {
    let cp = clamp(progress, 0.0, 1.0);
    let edge = c.roundness * MAX_CYLINDER_EDGE_FRACTION;
    if edge <= 0.0 {
        return (1.0, (((cp - 0.5) * PI).sin() + 1.0) * 0.5);
    }
    if cp < edge {
        let a = -PI * 0.5 + (cp / edge) * (PI * 0.5);
        return (1.0 - edge + edge * a.cos(), (edge + edge * a.sin()) * 0.5);
    }
    if cp > 1.0 - edge {
        let a = ((cp - (1.0 - edge)) / edge) * (PI * 0.5);
        return (
            1.0 - edge + edge * a.cos(),
            1.0 - edge * 0.5 + (edge * a.sin()) * 0.5,
        );
    }
    let mid = (cp - edge) / (1.0 - edge * 2.0);
    (1.0, edge * 0.5 + mid * (1.0 - edge))
}

#[inline(always)]
fn morphed_cylinder_profile_at(c: &SurfaceConfig, progress: f64) -> (f64, f64) {
    let (r, v) = cylinder_profile_at(c, progress);
    morph_profile(c, progress, r, v)
}

#[inline(always)]
fn cone_profile_at(c: &SurfaceConfig, progress: f64) -> (f64, f64) {
    let cp = clamp(progress, 0.0, 1.0);
    let tip = c.tip_roundness * MAX_CONE_TIP_FRACTION;
    let base = c.base_roundness * MAX_CONE_BASE_FRACTION;
    if base > 0.0 && cp < base {
        let t = cp / base;
        return (
            cubic(1.0 - base, 1.0, 1.0 - base * 0.5, 1.0 - base, t),
            cubic(0.0, 0.0, base * 0.5, base, t),
        );
    }
    if tip > 0.0 && cp > 1.0 - tip {
        let t = (cp - (1.0 - tip)) / tip;
        return (
            cubic(tip, tip * 0.5, tip * 0.25, 0.0, t),
            cubic(1.0 - tip, 1.0 - tip * 0.5, 1.0, 1.0, t),
        );
    }
    (1.0 - cp, cp)
}

#[inline(always)]
fn morphed_cone_profile_at(c: &SurfaceConfig, progress: f64) -> (f64, f64) {
    let (r, v) = cone_profile_at(c, progress);
    morph_profile(c, progress, r, v)
}

pub const SILHOUETTE_SAMPLES: usize = 32;

/// Precomputed (cos, sin) for 32 equally spaced silhouette angles.
const SILHOUETTE_DIRS: [Vec2; SILHOUETTE_SAMPLES] = [
    [1.0, 0.0],
    [0.9807852804032304, 0.19509032201612825],
    [0.9238795325112867, 0.3826834323650898],
    [0.8314696123025452, 0.5555702330196022],
    [0.7071067811865476, 0.7071067811865475],
    [0.5555702330196023, 0.8314696123025452],
    [0.38268343236508984, 0.9238795325112867],
    [0.19509032201612833, 0.9807852804032304],
    [0.0, 1.0],
    [-0.1950903220161282, 0.9807852804032304],
    [-0.3826834323650897, 0.9238795325112867],
    [-0.5555702330196022, 0.8314696123025453],
    [-0.7071067811865475, 0.7071067811865476],
    [-0.8314696123025452, 0.5555702330196023],
    [-0.9238795325112867, 0.3826834323650899],
    [-0.9807852804032304, 0.19509032201612836],
    [-1.0, 0.0],
    [-0.9807852804032304, -0.19509032201612814],
    [-0.9238795325112868, -0.38268343236508967],
    [-0.8314696123025455, -0.5555702330196018],
    [-0.7071067811865477, -0.7071067811865475],
    [-0.5555702330196022, -0.8314696123025452],
    [-0.38268343236508995, -0.9238795325112866],
    [-0.1950903220161284, -0.9807852804032304],
    [0.0, -1.0],
    [0.1950903220161281, -0.9807852804032304],
    [0.3826834323650896, -0.9238795325112868],
    [0.555570233019602, -0.8314696123025455],
    [0.7071067811865474, -0.7071067811865477],
    [0.8314696123025452, -0.5555702330196022],
    [0.9238795325112866, -0.38268343236508995],
    [0.9807852804032303, -0.19509032201612844],
];

#[inline(always)]
fn lp_support_precomp(
    rx: f64,
    ry: f64,
    rz: f64,
    inv_p: f64,
    qm1: f64,
    finite: bool,
    d: Vec3,
) -> Vec3 {
    if !finite {
        return [
            if d[0] >= 0.0 { rx } else { -rx },
            if d[1] >= 0.0 { ry } else { -ry },
            if d[2] >= 0.0 { rz } else { -rz },
        ];
    }
    let ax = (rx * d[0]).abs();
    let ay = (ry * d[1]).abs();
    let az = (rz * d[2]).abs();
    let px = ax.powf(qm1);
    let py = ay.powf(qm1);
    let pz = az.powf(qm1);
    // Note: ax^q == ax * ax^(q-1) -> saves 3 powf calls!
    let sum = ax * px + ay * py + az * pz;
    if sum <= 1e-18 {
        return [0.0, 0.0, 0.0];
    }
    let inv_denom = sum.powf(-inv_p);
    [
        rx * d[0].signum() * px * inv_denom,
        ry * d[1].signum() * py * inv_denom,
        rz * d[2].signum() * pz * inv_denom,
    ]
}

#[inline(always)]
fn capsule_support(rx: f64, ry_cap: f64, rz: f64, straight_half: f64, d: Vec3) -> Vec3 {
    let denom = ((rx * d[0]).powi(2) + (ry_cap * d[1]).powi(2) + (rz * d[2]).powi(2)).sqrt();
    let (ex, ey, ez) = if denom > 1e-12 {
        let inv = 1.0 / denom;
        (rx * rx * d[0] * inv, ry_cap * ry_cap * d[1] * inv, rz * rz * d[2] * inv)
    } else {
        (0.0, 0.0, 0.0)
    };
    let seg_y = if d[1] >= 0.0 {
        straight_half
    } else {
        -straight_half
    };
    [ex, ey + seg_y, ez]
}

/// Computes a 32-point convex silhouette in cyclic order with zero heap allocation.
/// Precomputes shape invariants (Lp exponents or 33-point revolution profile) ONCE per shape!
pub fn compute_silhouette(
    pose: &PoseTransform,
    c: &SurfaceConfig,
    out: &mut [Vec2; SILHOUETTE_SAMPLES],
) -> usize {
    let rx = c.width * 0.5;
    let ry = c.height * 0.5;
    let rz = c.depth * 0.5;
    let fl = if pose.perspective.abs() < 0.0001 {
        0.0
    } else {
        FOCAL_LENGTH / pose.perspective
    };

    match c.kind {
        SurfaceType::Cube | SurfaceType::Diamond => {
            let p = if c.kind == SurfaceType::Cube {
                cube_exponent(c)
            } else {
                diamond_exponent(c)
            };
            let finite = p.is_finite();
            let inv_p = if finite { 1.0 / p } else { 0.0 };
            let q = if finite { p / (p - 1.0) } else { 1.0 };
            let qm1 = q - 1.0;
            for i in 0..SILHOUETTE_SAMPLES {
                let [dx, dy] = SILHOUETTE_DIRS[i];
                let d0 = pose.world_dir_to_local([dx, dy, 0.0]);
                let mut pw = pose.transform_point(lp_support_precomp(
                    rx, ry, rz, inv_p, qm1, finite, d0,
                ));
                if fl != 0.0 {
                    let dz = (dx * pw[0] + dy * pw[1]) / (fl - pw[2]).max(1.0);
                    let d1 = pose.world_dir_to_local([dx, dy, dz]);
                    pw = pose.transform_point(lp_support_precomp(
                        rx, ry, rz, inv_p, qm1, finite, d1,
                    ));
                }
                out[i] = project_point(pw, pose.perspective);
            }
        }
        SurfaceType::Hexagon => {
            // Rounded 3D hexagonal cushion: Minkowski sum of a regular hexagon in XY
            // with a 3D ellipsoid bevel so all 6 faces and edges stay smooth and convex.
            let bevel = clamp(c.roundness * 0.25, 0.08, 0.45);
            let core_rx = rx * (1.0 - bevel);
            let core_ry = ry * (1.0 - bevel);
            let core_rz = rz * 0.28;
            let pad_rx = rx * bevel;
            let pad_ry = ry * bevel;
            let pad_rz = rz * 0.72;
            const HEX_VERTS: [[f64; 2]; 6] = [
                [1.0, 0.0],
                [0.5, 0.8660254037844386],
                [-0.5, 0.8660254037844386],
                [-1.0, 0.0],
                [-0.5, -0.8660254037844386],
                [0.5, -0.8660254037844386],
            ];
            let support_hex = |d: Vec3| -> Vec3 {
                let mut best_dot = f64::NEG_INFINITY;
                let mut best_x = core_rx;
                let mut best_y = 0.0;
                for v in HEX_VERTS {
                    let vx = core_rx * v[0];
                    let vy = core_ry * v[1];
                    let dot = vx * d[0] + vy * d[1];
                    if dot > best_dot {
                        best_dot = dot;
                        best_x = vx;
                        best_y = vy;
                    }
                }
                let best_z = if d[2] >= 0.0 { core_rz } else { -core_rz };
                let denom = ((pad_rx * d[0]).powi(2)
                    + (pad_ry * d[1]).powi(2)
                    + (pad_rz * d[2]).powi(2))
                .sqrt()
                .max(1e-12);
                [
                    best_x + pad_rx * pad_rx * d[0] / denom,
                    best_y + pad_ry * pad_ry * d[1] / denom,
                    best_z + pad_rz * pad_rz * d[2] / denom,
                ]
            };
            for i in 0..SILHOUETTE_SAMPLES {
                let [dx, dy] = SILHOUETTE_DIRS[i];
                let d0 = pose.world_dir_to_local([dx, dy, 0.0]);
                let mut pw = pose.transform_point(support_hex(d0));
                if fl != 0.0 {
                    let dz = (dx * pw[0] + dy * pw[1]) / (fl - pw[2]).max(1.0);
                    let d1 = pose.world_dir_to_local([dx, dy, dz]);
                    pw = pose.transform_point(support_hex(d1));
                }
                out[i] = project_point(pw, pose.perspective);
            }
        }
        SurfaceType::Capsule => {
            let ry_cap = rx.min(ry);
            let straight = (ry - ry_cap).max(0.0);
            for i in 0..SILHOUETTE_SAMPLES {
                let [dx, dy] = SILHOUETTE_DIRS[i];
                let d0 = pose.world_dir_to_local([dx, dy, 0.0]);
                let mut pw = pose.transform_point(capsule_support(rx, ry_cap, rz, straight, d0));
                if fl != 0.0 {
                    let dz = (dx * pw[0] + dy * pw[1]) / (fl - pw[2]).max(1.0);
                    let d1 = pose.world_dir_to_local([dx, dy, dz]);
                    pw = pose.transform_point(capsule_support(rx, ry_cap, rz, straight, d1));
                }
                out[i] = project_point(pw, pose.perspective);
            }
        }
        SurfaceType::Cone | SurfaceType::Cylinder => {
            let is_cone = c.kind == SurfaceType::Cone;
            // Precompute 1D revolution profile ONCE per shape (33 samples on stack!)
            const PROF_N: usize = 33;
            let mut prof_rs = [0.0f64; PROF_N];
            let mut prof_y = [0.0f64; PROF_N];
            for k in 0..PROF_N {
                let prog = (k as f64) / ((PROF_N - 1) as f64);
                let (rs, vp) = if is_cone {
                    morphed_cone_profile_at(c, prog)
                } else {
                    morphed_cylinder_profile_at(c, prog)
                };
                prof_rs[k] = rs;
                prof_y[k] = if is_cone {
                    ry - c.height * vp
                } else {
                    -ry + c.height * vp
                };
            }
            let support_rev = |d: Vec3| -> Vec3 {
                let sx = rx * d[0];
                let sz = rz * d[2];
                let rh = sx.hypot(sz);
                let (sin_l, cos_l) = if rh > 1e-12 {
                    (sx / rh, sz / rh)
                } else {
                    (0.0, 1.0)
                };
                let mut best_dot = f64::NEG_INFINITY;
                let mut best_rs = prof_rs[0];
                let mut best_y = prof_y[0];
                let dy = d[1];
                for k in 0..PROF_N {
                    let dot = rh * prof_rs[k] + dy * prof_y[k];
                    if dot > best_dot {
                        best_dot = dot;
                        best_rs = prof_rs[k];
                        best_y = prof_y[k];
                    }
                }
                [rx * best_rs * sin_l, best_y, rz * best_rs * cos_l]
            };
            for i in 0..SILHOUETTE_SAMPLES {
                let [dx, dy] = SILHOUETTE_DIRS[i];
                let d0 = pose.world_dir_to_local([dx, dy, 0.0]);
                let mut pw = pose.transform_point(support_rev(d0));
                if fl != 0.0 {
                    let dz = (dx * pw[0] + dy * pw[1]) / (fl - pw[2]).max(1.0);
                    let d1 = pose.world_dir_to_local([dx, dy, dz]);
                    pw = pose.transform_point(support_rev(d1));
                }
                out[i] = project_point(pw, pose.perspective);
            }
        }
        _ => {
            // Sphere/Mickey/Cursor/Trapezoid fallback
            for i in 0..SILHOUETTE_SAMPLES {
                let [dx, dy] = SILHOUETTE_DIRS[i];
                let d0 = pose.world_dir_to_local([dx, dy, 0.0]);
                let denom = ((rx * d0[0]).powi(2) + (ry * d0[1]).powi(2) + (rz * d0[2]).powi(2))
                    .sqrt()
                    .max(1e-12);
                let lp = [
                    rx * rx * d0[0] / denom,
                    ry * ry * d0[1] / denom,
                    rz * rz * d0[2] / denom,
                ];
                out[i] = pose.project_local(lp);
            }
        }
    }
    SILHOUETTE_SAMPLES
}

// --- Precomputed front-sheet sampler for fast O(1) eye projection ---

const FRONT_TABLE_N: usize = 33;

pub struct FrontSampler {
    kind: SurfaceType,
    rx: f64,
    ry: f64,
    rz: f64,
    height: f64,
    exp: f64,
    inv_exp: f64,
    v_dir: f64,
    /// For Cone/Cylinder: radiusScale indexed by uniform `vertical_progress` in `[0, 1]`.
    rs_table: [f64; FRONT_TABLE_N],
}

impl FrontSampler {
    /// Builds a stack-allocated front-sheet sampler ONCE per frame (zero heap).
    pub fn new(c: &SurfaceConfig) -> Self {
        let rx = if c.width != 0.0 { c.width * 0.5 } else { 1.0 };
        let ry = if c.height != 0.0 { c.height * 0.5 } else { 1.0 };
        let rz = if c.depth != 0.0 { c.depth * 0.5 } else { 1.0 };
        let exp = match c.kind {
            SurfaceType::Cube => cube_exponent(c),
            SurfaceType::Diamond => diamond_exponent(c),
            _ => 2.0,
        };
        let inv_exp = if exp.is_finite() { 1.0 / exp } else { 0.0 };
        let v_dir = if c.kind == SurfaceType::Cone { -1.0 } else { 1.0 };
        let mut rs_table = [1.0f64; FRONT_TABLE_N];

        if matches!(c.kind, SurfaceType::Cone | SurfaceType::Cylinder) {
            let is_cone = c.kind == SurfaceType::Cone;
            if is_cone
                && c.morph_roundness <= 0.0
                && c.tip_roundness <= 0.0
                && c.base_roundness <= 0.0
            {
                for k in 0..FRONT_TABLE_N {
                    rs_table[k] = 1.0 - (k as f64) / ((FRONT_TABLE_N - 1) as f64);
                }
            } else {
                // Single monotone sweep of 65 profile points to invert v(p) -> r(v) in O(N) total!
                const SWEEP: usize = 65;
                let mut pv = [0.0f64; SWEEP];
                let mut pr = [0.0f64; SWEEP];
                for s in 0..SWEEP {
                    let prog = (s as f64) / ((SWEEP - 1) as f64);
                    let (rs, vp) = if is_cone {
                        morphed_cone_profile_at(c, prog)
                    } else {
                        morphed_cylinder_profile_at(c, prog)
                    };
                    pr[s] = rs;
                    pv[s] = vp;
                }
                let mut j = 0usize;
                for k in 0..FRONT_TABLE_N {
                    let target_v = (k as f64) / ((FRONT_TABLE_N - 1) as f64);
                    while j + 1 < SWEEP - 1 && pv[j + 1] < target_v {
                        j += 1;
                    }
                    let dv = pv[j + 1] - pv[j];
                    let t = if dv.abs() > 1e-12 {
                        clamp((target_v - pv[j]) / dv, 0.0, 1.0)
                    } else {
                        0.0
                    };
                    rs_table[k] = pr[j] + (pr[j + 1] - pr[j]) * t;
                }
            }
        }

        Self {
            kind: c.kind,
            rx,
            ry,
            rz,
            height: c.height,
            exp,
            inv_exp,
            v_dir,
            rs_table,
        }
    }

    #[inline(always)]
    fn ellipsoid(&self, x: f64, y: f64, ry: f64, cy: f64) -> SurfaceSample {
        let ly = y - cy;
        let rem = (1.0 - (x / self.rx).powi(2) - (ly / ry).powi(2)).max(0.0);
        let z = self.rz * rem.sqrt();
        SurfaceSample {
            point: [x, y, z],
            normal: normalize3([
                x / (self.rx * self.rx),
                ly / (ry * ry),
                z / (self.rz * self.rz),
            ]),
        }
    }

    #[inline(always)]
    pub fn sample(&self, x: f64, y: f64) -> SurfaceSample {
        match self.kind {
            SurfaceType::Sphere
            | SurfaceType::Mickey
            | SurfaceType::Trapezoid
            | SurfaceType::Hexagon => {
                self.ellipsoid(x, y, self.ry, 0.0)
            }
            SurfaceType::Capsule => {
                let cap_ry = self.rx.min(self.ry);
                let straight = (self.ry - cap_ry).max(0.0);
                let cy = if y < -straight {
                    -straight
                } else if y > straight {
                    straight
                } else {
                    y
                };
                self.ellipsoid(x, y, cap_ry, cy)
            }
            SurfaceType::Cube | SurfaceType::Diamond => {
                if !self.exp.is_finite() {
                    return SurfaceSample {
                        point: [clamp(x, -self.rx, self.rx), clamp(y, -self.ry, self.ry), self.rz],
                        normal: [0.0, 0.0, 1.0],
                    };
                }
                let ny = clamp(y / self.ry, -1.0, 1.0);
                let ny_e = ny.abs().powf(self.exp);
                let avail_x = (1.0 - ny_e).max(0.0).powf(self.inv_exp);
                let sx = clamp(x, -self.rx * avail_x, self.rx * avail_x);
                let nx = sx / self.rx;
                let nz = (1.0 - nx.abs().powf(self.exp) - ny_e)
                    .max(0.0)
                    .powf(self.inv_exp);
                let pt = [sx, ny * self.ry, self.rz * nz];
                let em1 = self.exp - 1.0;
                let normal = normalize3([
                    signed_pow(nx, em1) / self.rx,
                    signed_pow(ny, em1) / self.ry,
                    signed_pow(nz, em1) / self.rz,
                ]);
                SurfaceSample { point: pt, normal }
            }
            SurfaceType::Cone | SurfaceType::Cylinder | SurfaceType::Cursor => {
                let vp = clamp(0.5 + self.v_dir * (y / self.height), 0.0, 1.0);
                let fidx = vp * ((FRONT_TABLE_N - 1) as f64);
                let i0 = (fidx as usize).min(FRONT_TABLE_N - 2);
                let frac = fidx - (i0 as f64);
                let rs = self.rs_table[i0] + (self.rs_table[i0 + 1] - self.rs_table[i0]) * frac;
                let ds = (self.rs_table[i0 + 1] - self.rs_table[i0]) * ((FRONT_TABLE_N - 1) as f64);
                let srx = self.rx * rs;
                let srz = self.rz * rs;
                let sx = clamp(x, -srx, srx);
                let rem = if srx > 0.0 {
                    (1.0 - (sx / srx).powi(2)).max(0.0)
                } else {
                    0.0
                };
                let rad_rem = rem.sqrt();
                let z = srz * rad_rem;
                let rad_safe = rad_rem.max(0.0001);
                let depth_ratio = self.rz / self.rx;
                let dxd = if srx * rad_safe != 0.0 {
                    (-depth_ratio * sx) / (srx * rad_safe)
                } else {
                    0.0
                };
                let dyd = if self.height * rad_safe != 0.0 {
                    (self.v_dir * self.rz * ds) / (self.height * rad_safe)
                } else {
                    0.0
                };
                SurfaceSample {
                    point: [sx, y, z],
                    normal: normalize3([-dxd, -dyd, 1.0]),
                }
            }
        }
    }
}

/// Depth radius of a body node along the camera Z axis (for back/front sorting).
#[inline(always)]
pub fn node_camera_depth_radius(
    head_orient: Quat,
    node_rot_rad: Vec3,
    surface: &SurfaceConfig,
) -> f64 {
    let local_q = crate::math::quat_from_euler(node_rot_rad[0], node_rot_rad[1], node_rot_rad[2]);
    let combined = crate::math::mul_quat(head_orient, local_q);
    let ax = rotate_quat(combined, [1.0, 0.0, 0.0])[2] * (surface.width * 0.5);
    let ay = rotate_quat(combined, [0.0, 1.0, 0.0])[2] * (surface.height * 0.5);
    let az = rotate_quat(combined, [0.0, 0.0, 1.0])[2] * (surface.depth * 0.5);
    (ax * ax + ay * ay + az * az).sqrt()
}
