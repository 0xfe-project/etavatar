import { Path2D, type CanvasRenderingContext2D } from 'nsh';
import type { AvatarCharacter, CharacterScene } from '../avatar-core/index.js';
import type { AvatarColor } from './presets.js';

const VIEWBOX_SIZE = 360;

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

  // Back body nodes
  if (round < 0.999 && geometry.backPaths.length > 0) {
    cx.save();
    cx.globalAlpha = scene.opacity * (1 - round);
    cx.fillStyle = color.hex;
    for (const d of geometry.backPaths) {
      if (!d) continue;
      cx.fill(new Path2D(d));
    }
    cx.restore();
  }

  // Primary head
  const headPath = geometry.headPath ? new Path2D(geometry.headPath) : null;
  if (headPath && round < 0.999) {
    cx.fillStyle = color.hex;
    cx.fill(headPath);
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
    cx.fillStyle = color.hex;
    for (let i = 0; i < geometry.frontPaths.length; i++) {
      const d = geometry.frontPaths[i];
      if (!d) continue;
      const clipD = geometry.frontClipPaths[i];
      cx.save();
      if (clipD) cx.clip(new Path2D(clipD));
      cx.fill(new Path2D(d));
      cx.restore();
    }
    cx.restore();
  }

  // Spinner core disc
  if (spinner && round > 0.001 && spinner.disc) {
    cx.save();
    cx.globalAlpha = scene.opacity * round;
    cx.fillStyle = color.hex;
    cx.fill(new Path2D(spinner.disc));
    cx.restore();
  }

  cx.restore();
  cx.restore();
}
