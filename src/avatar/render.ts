import { Path2D, type CanvasRenderingContext2D } from 'nsh';
import type { AvatarCharacter, CharacterScene } from '../avatar-core/index.js';
import type { AvatarColor } from './presets.js';

const VIEWBOX_SIZE = 360;
const HALF_VIEW = VIEWBOX_SIZE / 2;

function fillFaux3D(
  cx: CanvasRenderingContext2D,
  path: Path2D,
  color: AvatarColor,
  radius: number,
  shadeOverlay?: string
) {
  cx.save();
  cx.clip(path);

  const main = cx.createRadialGradient(
    -radius * 0.36,
    -radius * 0.38,
    radius * 0.08,
    radius * 0.1,
    radius * 0.14,
    radius * 1.85
  );
  main.addColorStop(0, color.highlight);
  main.addColorStop(0.68, color.hex);
  main.addColorStop(1, color.shadow);
  cx.fillStyle = main;
  cx.fillRect(-HALF_VIEW - 40, -HALF_VIEW - 40, VIEWBOX_SIZE + 80, VIEWBOX_SIZE + 80);

  // Soft top-left specular sheen
  cx.save();
  cx.translate(-radius * 0.32, -radius * 0.38);
  cx.rotate(-0.42);
  cx.scale(1.16, 0.72);
  const spec = cx.createRadialGradient(0, 0, 0, 0, 0, radius * 0.56);
  spec.addColorStop(0, 'rgba(255, 255, 255, 0.30)');
  spec.addColorStop(0.55, 'rgba(255, 255, 255, 0.08)');
  spec.addColorStop(1, 'rgba(255, 255, 255, 0)');
  cx.fillStyle = spec;
  cx.beginPath();
  cx.arc(0, 0, radius * 0.56, 0, Math.PI * 2);
  cx.fill();
  cx.restore();

  // Subtle bottom-right bounce rim light
  const rim = cx.createRadialGradient(
    radius * 0.44,
    radius * 0.52,
    radius * 0.05,
    radius * 0.44,
    radius * 0.52,
    radius * 0.82
  );
  rim.addColorStop(0, color.rim);
  rim.addColorStop(1, 'rgba(255, 255, 255, 0)');
  cx.save();
  cx.globalAlpha = 0.32;
  cx.fillStyle = rim;
  cx.fillRect(-HALF_VIEW - 40, -HALF_VIEW - 40, VIEWBOX_SIZE + 80, VIEWBOX_SIZE + 80);
  cx.restore();

  if (shadeOverlay) {
    cx.fillStyle = shadeOverlay;
    cx.fillRect(-HALF_VIEW - 40, -HALF_VIEW - 40, VIEWBOX_SIZE + 80, VIEWBOX_SIZE + 80);
  }

  cx.restore();
}

export function drawCharacterScene(
  cx: CanvasRenderingContext2D,
  width: number,
  height: number,
  character: Readonly<AvatarCharacter>,
  scene: Readonly<CharacterScene>,
  color: AvatarColor
) {
  const side = Math.min(width, height);
  if (side <= 0) return;
  const scale = side / VIEWBOX_SIZE;
  const { geometry, transform, spinner } = scene;
  const round = spinner?.round ?? 0;
  const bodyRadius = Math.max(
    80,
    (character.body.primary.width + character.body.primary.height) / 4
  );

  cx.clearRect(0, 0, width, height);
  cx.save();
  cx.translate(width / 2, height / 2);
  cx.scale(scale, scale);

  // Spinner marks drawn behind the body (untransformed)
  if (spinner && spinner.marks.length > 0) {
    for (const mark of spinner.marks) {
      if (!mark.d || mark.opacity <= 0.001) continue;
      const path = new Path2D(mark.d);
      cx.save();
      cx.globalAlpha = mark.opacity;
      if (mark.strokeWidth === undefined) {
        cx.fillStyle = color.hex;
        cx.fill(path);
      } else {
        cx.strokeStyle = color.hex;
        cx.lineWidth = mark.strokeWidth;
        cx.lineCap = 'round';
        cx.lineJoin = 'round';
        cx.stroke(path);
      }
      cx.restore();
    }
  }

  // Moved body group
  cx.save();
  cx.globalAlpha = scene.opacity;
  cx.transform(
    transform[0],
    transform[1],
    transform[2],
    transform[3],
    transform[4],
    transform[5]
  );

  const outline = character.style?.outline?.enabled ? character.style.outline : null;
  if (outline && round < 0.999) {
    cx.save();
    cx.globalAlpha = scene.opacity * outline.opacity * (1 - round);
    cx.strokeStyle = outline.color;
    cx.lineWidth = outline.width * 2;
    cx.lineJoin = 'round';
    for (const d of geometry.backPaths) {
      if (d) cx.stroke(new Path2D(d));
    }
    if (geometry.headPath) cx.stroke(new Path2D(geometry.headPath));
    for (const d of geometry.frontPaths) {
      if (d) cx.stroke(new Path2D(d));
    }
    cx.restore();
  }

  // Back body nodes (slightly deeper shade for 3D separation)
  if (round < 0.999 && geometry.backPaths.length > 0) {
    cx.save();
    cx.globalAlpha = scene.opacity * (1 - round);
    for (const d of geometry.backPaths) {
      if (!d) continue;
      fillFaux3D(cx, new Path2D(d), color, bodyRadius, 'rgba(0, 0, 0, 0.025)');
    }
    cx.restore();
  }

  // Primary head
  const headPath = geometry.headPath ? new Path2D(geometry.headPath) : null;
  if (headPath && round < 0.999) {
    fillFaux3D(cx, headPath, color, bodyRadius);
  }

  // Face (eyes, optional nose/mouth) clipped to head silhouette
  if (headPath && round < 0.999) {
    cx.save();
    cx.clip(headPath);
    cx.globalAlpha = scene.opacity * (1 - round);
    cx.fillStyle = color.eye;
    if (geometry.leftVisible && geometry.leftPath) {
      cx.fill(new Path2D(geometry.leftPath));
    }
    if (geometry.rightVisible && geometry.rightPath) {
      cx.fill(new Path2D(geometry.rightPath));
    }
    if (geometry.nosePath) {
      cx.fill(new Path2D(geometry.nosePath));
    }
    if (geometry.mouthPath) {
      cx.fill(new Path2D(geometry.mouthPath));
    }
    cx.restore();
  }

  // Front body nodes (with optional occlusion clip)
  if (round < 0.999 && geometry.frontPaths.length > 0) {
    cx.save();
    cx.globalAlpha = scene.opacity * (1 - round);
    for (let i = 0; i < geometry.frontPaths.length; i++) {
      const d = geometry.frontPaths[i];
      if (!d) continue;
      const clipD = geometry.frontClipPaths[i];
      cx.save();
      if (clipD) cx.clip(new Path2D(clipD));
      fillFaux3D(cx, new Path2D(d), color, bodyRadius);
      cx.restore();
    }
    cx.restore();
  }

  // Spinner core disc
  if (spinner && round > 0.001 && spinner.disc) {
    cx.save();
    cx.globalAlpha = scene.opacity * round;
    fillFaux3D(cx, new Path2D(spinner.disc), color, bodyRadius);
    cx.restore();
  }

  cx.restore();
  cx.restore();
}
