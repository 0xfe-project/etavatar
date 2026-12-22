//! Zero-allocation 3D math primitives for etavatar.

use std::f64::consts::PI;

pub const RADIUS: f64 = 120.0;
pub const FOCAL_LENGTH: f64 = 620.0;
pub const DEG_TO_RAD: f64 = PI / 180.0;
pub const RAD_TO_DEG: f64 = 180.0 / PI;

pub type Vec2 = [f64; 2];
pub type Vec3 = [f64; 3];
pub type Quat = [f64; 4]; // [w, x, y, z]

#[inline(always)]
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

#[inline(always)]
pub fn radians(deg: f64) -> f64 {
    deg * DEG_TO_RAD
}

#[inline(always)]
pub fn normalize3(v: Vec3) -> Vec3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        let inv = 1.0 / len;
        [v[0] * inv, v[1] * inv, v[2] * inv]
    }
}

#[inline(always)]
pub fn normalize_quat(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        let inv = 1.0 / len;
        [q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv]
    }
}

#[inline(always)]
pub fn mul_quat(a: Quat, b: Quat) -> Quat {
    normalize_quat([
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ])
}

#[inline(always)]
pub fn quat_from_axis_angle(axis: Vec3, angle: f64) -> Quat {
    let half = angle * 0.5;
    let s = half.sin();
    normalize_quat([half.cos(), axis[0] * s, axis[1] * s, axis[2] * s])
}

#[inline(always)]
pub fn quat_from_euler(x: f64, y: f64, z: f64) -> Quat {
    let qx = quat_from_axis_angle([1.0, 0.0, 0.0], x);
    let qy = quat_from_axis_angle([0.0, 1.0, 0.0], y);
    let qz = quat_from_axis_angle([0.0, 0.0, 1.0], z);
    mul_quat(mul_quat(qz, qx), qy)
}

#[inline(always)]
pub fn quat_to_euler(q: Quat) -> Vec3 {
    let [w, x, y, z] = q;
    let m00 = 1.0 - 2.0 * (y * y + z * z);
    let m01 = 2.0 * (x * y - z * w);
    let m10 = 2.0 * (x * y + z * w);
    let m11 = 1.0 - 2.0 * (x * x + z * z);
    let m20 = 2.0 * (x * z - y * w);
    let m21 = 2.0 * (y * z + x * w);
    let m22 = 1.0 - 2.0 * (x * x + y * y);

    let ex = clamp(m21, -1.0, 1.0).asin();
    let (ey, ez) = if m21.abs() < 0.99999 {
        ((-m20).atan2(m22), (-m01).atan2(m11))
    } else {
        (0.0, m10.atan2(m00))
    };
    [ex, ey, ez]
}

#[inline(always)]
pub fn slerp_quat(from: Quat, to: Quat, t: f64) -> Quat {
    let a = normalize_quat(from);
    let mut b = normalize_quat(to);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        return normalize_quat([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]);
    }
    let theta = clamp(dot, -1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    normalize_quat([
        a[0] * wa + b[0] * wb,
        a[1] * wa + b[1] * wb,
        a[2] * wa + b[2] * wb,
        a[3] * wa + b[3] * wb,
    ])
}

#[inline(always)]
pub fn rotate_quat(q: Quat, p: Vec3) -> Vec3 {
    let [w, x, y, z] = q;
    let [px, py, pz] = p;
    let tx = 2.0 * (y * pz - z * py);
    let ty = 2.0 * (z * px - x * pz);
    let tz = 2.0 * (x * py - y * px);
    [
        px + w * tx + (y * tz - z * ty),
        py + w * ty + (z * tx - x * tz),
        pz + w * tz + (x * ty - y * tx),
    ]
}

#[inline(always)]
pub fn quat_to_mat3(q: Quat) -> [Vec3; 3] {
    [
        rotate_quat(q, [1.0, 0.0, 0.0]),
        rotate_quat(q, [0.0, 1.0, 0.0]),
        rotate_quat(q, [0.0, 0.0, 1.0]),
    ]
}

#[inline(always)]
pub fn clip_orientation(rotation: Vec3) -> Quat {
    mul_quat(
        quat_from_axis_angle([0.0, 0.0, 1.0], -rotation[2] * DEG_TO_RAD),
        mul_quat(
            quat_from_axis_angle([0.0, 1.0, 0.0], rotation[1] * DEG_TO_RAD),
            quat_from_axis_angle([1.0, 0.0, 0.0], -rotation[0] * DEG_TO_RAD),
        ),
    )
}

/// The rotation in degrees that [`clip_orientation`] turns into `orientation`.
pub fn clip_rotation(orientation: Quat) -> Vec3 {
    let [w, x, y, z] = orientation;
    let m20 = 2.0 * (x * z - y * w);
    let pitch = (2.0 * (y * z + x * w)).atan2(1.0 - 2.0 * (x * x + y * y));
    let yaw = clamp(-m20, -1.0, 1.0).asin();
    let roll = (2.0 * (x * y + z * w)).atan2(1.0 - 2.0 * (y * y + z * z));
    [-pitch * RAD_TO_DEG, yaw * RAD_TO_DEG, -roll * RAD_TO_DEG]
}

#[inline(always)]
pub fn frame_orientation(rotation: Vec3, given: Option<Quat>) -> Quat {
    match given {
        Some(g) => mul_quat(clip_orientation(rotation), g),
        None => clip_orientation(rotation),
    }
}

#[inline(always)]
pub fn project_point(p: Vec3, perspective: f64) -> Vec2 {
    let denom = FOCAL_LENGTH - p[2] * perspective;
    let scale = if denom.abs() < 0.0001 {
        FOCAL_LENGTH / 0.0001
    } else {
        FOCAL_LENGTH / denom
    };
    [p[0] * scale, p[1] * scale]
}

#[inline(always)]
pub fn signed_pow(v: f64, exp: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else if v > 0.0 {
        v.powf(exp)
    } else {
        -(-v).powf(exp)
    }
}
