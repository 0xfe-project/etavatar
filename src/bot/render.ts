import type { CanvasRenderingContext2D } from 'nsh';
import type { BotFrame } from './engine';
import { DEMI_VIEWBOX, RAYON, type Point } from './shape';
import type { BotColor } from './skins';

function traceSmoothClosed(cx: CanvasRenderingContext2D, pts: Point[], tension = 1 / 6) {
  const n = pts.length;
  if (n < 3) return;
  cx.beginPath();
  cx.moveTo(pts[0]!.x, pts[0]!.y);
  for (let i = 0; i < n; i++) {
    const p0 = pts[(i - 1 + n) % n]!;
    const p1 = pts[i]!;
    const p2 = pts[(i + 1) % n]!;
    const p3 = pts[(i + 2) % n]!;
    const c1x = p1.x + (p2.x - p0.x) * tension;
    const c1y = p1.y + (p2.y - p0.y) * tension;
    const c2x = p2.x - (p3.x - p1.x) * tension;
    const c2y = p2.y - (p3.y - p1.y) * tension;
    cx.bezierCurveTo(c1x, c1y, c2x, c2y, p2.x, p2.y);
  }
  cx.closePath();
}

function fillFaux3D(cx: CanvasRenderingContext2D, color: BotColor, radius: number) {
  const main = cx.createRadialGradient(
    -radius * 0.34,
    -radius * 0.36,
    radius * 0.08,
    radius * 0.08,
    radius * 0.12,
    radius * 1.38
  );
  main.addColorStop(0, color.highlight);
  main.addColorStop(0.52, color.hex);
  main.addColorStop(1, color.shadow);
  cx.fillStyle = main;
  cx.fillRect(-DEMI_VIEWBOX, -DEMI_VIEWBOX, DEMI_VIEWBOX * 2, DEMI_VIEWBOX * 2);

  cx.save();
  cx.translate(-radius * 0.3, -radius * 0.38);
  cx.rotate(-0.42);
  cx.scale(1.18, 0.72);
  const spec = cx.createRadialGradient(0, 0, 0, 0, 0, radius * 0.56);
  spec.addColorStop(0, 'rgba(255, 255, 255, 0.34)');
  spec.addColorStop(0.55, 'rgba(255, 255, 255, 0.10)');
  spec.addColorStop(1, 'rgba(255, 255, 255, 0)');
  cx.fillStyle = spec;
  cx.beginPath();
  cx.arc(0, 0, radius * 0.56, 0, Math.PI * 2);
  cx.fill();
  cx.restore();

  const rim = cx.createRadialGradient(
    radius * 0.42,
    radius * 0.5,
    radius * 0.05,
    radius * 0.42,
    radius * 0.5,
    radius * 0.78
  );
  rim.addColorStop(0, color.rim);
  rim.addColorStop(1, 'rgba(255, 255, 255, 0)');
  cx.save();
  cx.globalAlpha = 0.28;
  cx.fillStyle = rim;
  cx.fillRect(-DEMI_VIEWBOX, -DEMI_VIEWBOX, DEMI_VIEWBOX * 2, DEMI_VIEWBOX * 2);
  cx.restore();
}

export function drawAvatarFrame(
  cx: CanvasRenderingContext2D,
  width: number,
  height: number,
  frame: BotFrame,
  color: BotColor,
  options: { dropShadow?: boolean } = {}
) {
  const side = Math.min(width, height);
  if (side <= 0) return;
  const scale = side / (DEMI_VIEWBOX * 2);

  cx.clearRect(0, 0, width, height);
  cx.save();
  cx.translate(width / 2, height / 2);
  cx.scale(scale, scale);

  if (options.dropShadow) {
    cx.save();
    cx.translate(frame.offX * RAYON, RAYON * 1.12);
    cx.scale(1, 0.22);
    const sh = cx.createRadialGradient(0, 0, 0, 0, 0, RAYON * 0.92);
    sh.addColorStop(0, color.dropShadow);
    sh.addColorStop(1, 'rgba(0, 0, 0, 0)');
    cx.fillStyle = sh;
    cx.beginPath();
    cx.arc(0, 0, RAYON * 0.92, 0, Math.PI * 2);
    cx.fill();
    cx.restore();
  }

  cx.save();
  cx.globalAlpha = frame.bodyAlpha;
  traceSmoothClosed(cx, frame.bodyPoints);
  cx.clip();

  fillFaux3D(cx, color, RAYON);

  for (const eye of frame.eyes) {
    if (eye.alpha <= 0.01) continue;
    cx.save();
    cx.globalAlpha = frame.bodyAlpha * eye.alpha;
    cx.transform(eye.a, eye.b, eye.c, eye.d, eye.tx, eye.ty);
    const hw = Math.max(eye.w, 0.01) / 2;
    const hh = Math.max(eye.h, 0.01) / 2;
    const r = Math.min(hw, hh);
    cx.fillStyle = color.eye;
    cx.beginPath();
    cx.roundRect(-hw, -hh, hw * 2, hh * 2, r);
    cx.fill();
    cx.restore();
  }
  cx.restore();

  for (const dot of frame.dots) {
    cx.save();
    cx.globalAlpha = dot.opacity;
    cx.translate(dot.x, dot.y);
    if (dot.rot) cx.rotate(dot.rot);
    cx.beginPath();
    if (dot.poly && dot.poly.length >= 3) {
      cx.moveTo(dot.poly[0]!.x * RAYON, dot.poly[0]!.y * RAYON);
      for (let i = 1; i < dot.poly.length; i++) {
        cx.lineTo(dot.poly[i]!.x * RAYON, dot.poly[i]!.y * RAYON);
      }
      cx.closePath();
    } else {
      cx.arc(0, 0, dot.r, 0, Math.PI * 2);
    }
    cx.clip();
    fillFaux3D(cx, color, Math.max(dot.r * 1.4, 24));
    cx.restore();
  }

  cx.restore();
}
