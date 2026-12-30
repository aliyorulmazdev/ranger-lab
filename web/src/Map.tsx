import { useLayoutEffect, useRef } from "react";
import type { Trace, Zone } from "./api";
export function Arena({
  trace,
  frame,
  zone,
}: {
  trace: Trace;
  frame: number;
  zone: Zone;
}) {
  const ref = useRef<HTMLCanvasElement>(null);
  useLayoutEffect(() => {
    const el = ref.current!;
    const c = el.getContext("2d")!;
    const { frames, events } = trace[1],
      a = frames[frame];
    if (!a) return;
    function paint() {
      const w = el.clientWidth,
        h = el.clientHeight,
        r = Math.min(2, window.devicePixelRatio || 1);
      if (!h || !w) return;
      if (el.width !== Math.round(w * r) || el.height !== Math.round(h * r)) {
        el.width = Math.round(w * r);
        el.height = Math.round(h * r);
      }
      c.setTransform(r, 0, 0, r, 0, 0);
      c.clearRect(0, 0, w, h);
      c.translate(w / 2, h / 2);
      const size = Math.max(
        5.5,
        ...a.mobs.map(([p]) => Math.max(Math.abs(p[0]), Math.abs(p[1])) + 1.1),
        ...a.p.map((x) => Math.abs(x) + 1),
      );
      const z = Math.min(w, h) / (2 * size);
      const ring = (x: number, y: number, d: number, b: string, f?: string) => {
        c.beginPath();
        c.arc(x, y, d, 0, Math.PI * 2);
        if (f) {
          c.fillStyle = f;
          c.fill();
        }
        c.strokeStyle = b;
        c.stroke();
      };
      const label = (s: string, x: number, y: number, col: string) => {
        c.textAlign = "center";
        c.fillStyle = col;
        c.font = '11px "IBM Plex Mono",monospace';
        c.fillText(s, x, y);
      };
      c.lineWidth = 1;
      c.strokeStyle = "#87a49c17";
      c.beginPath();
      for (let i = -20; i <= 20; i++) {
        c.moveTo(-w, i * z);
        c.lineTo(w, i * z);
        c.moveTo(i * z, -h);
        c.lineTo(i * z, h);
      }
      c.stroke();
      for (let i = 1; i <= 5; i++) {
        c.setLineDash(i === 5 ? [] : [3, 6]);
        ring(0, 0, i * z, "#99bfb633");
      }
      c.setLineDash([]);
      for (let i = 0; i < 72; i++) {
        let v = (i * Math.PI) / 36;
        c.strokeStyle = i % 3 ? "#90b3aa36" : "#aed9ce88";
        c.beginPath();
        c.moveTo(Math.cos(v) * z * 5, Math.sin(v) * z * 5);
        c.lineTo(
          Math.cos(v) * (z * 5 - (i % 3 ? 3 : 7)),
          Math.sin(v) * (z * 5 - (i % 3 ? 3 : 7)),
        );
        c.stroke();
      }
      label("N", 0, -z * 5 + 21, "#94bdb1");
      const e = events
        .filter((x) => x.at <= frame + 1 && x.at + 14 >= frame + 1)
        .at(-1);
      if (e) {
        const { at, yaw, length, width, kind } = e.area;
        c.save();
        c.translate(at[0] * z, at[1] * z);
        c.rotate(yaw);
        c.globalAlpha = Math.min(1, (e.at + 14 - frame) / 9);
        c.beginPath();
        if (kind === 1) c.arc(0, 0, length * z, 0, Math.PI * 2);
        else if (kind === 2) c.rect(0, -width * z, length * z, width * z * 2);
        else {
          c.moveTo(0, 0);
          c.arc(0, 0, length * z, -width, width);
          c.closePath();
        }
        c.fillStyle = "#7ce1c832";
        c.strokeStyle = "#80dfc9";
        c.lineWidth = 1.5;
        c.fill();
        c.stroke();
        c.restore();
      }
      a.mobs.forEach(([p, yaw, hp], j) => {
        const x = p[0] * z,
          y = p[1] * z,
          hit = e?.hits.find((v) => v[0] === j);
        if (!hp && !hit) return;
        let body = (zone.mobs[j].radius * z) / 100;
        ring(x, y, body, "#8cb4c275", "#7795ae10");
        c.save();
        c.translate(x, y);
        c.rotate(yaw);
        c.beginPath();
        c.moveTo(0, 0);
        c.arc(
          0,
          0,
          Math.max(19, body + 12),
          (2 * Math.PI) / 3,
          (4 * Math.PI) / 3,
        );
        c.closePath();
        c.fillStyle = "#e76e5d39";
        c.fill();
        c.beginPath();
        c.moveTo(18, 0);
        c.lineTo(11, -4);
        c.lineTo(11, 4);
        c.fillStyle = "#efbe76";
        c.fill();
        c.restore();
        ring(
          x,
          y,
          10,
          hit ? "#fce8b5" : "#d8a26a",
          hit ? (hit[2] ? "#b54236" : "#437565") : "#322b25",
        );
        label(String(j + 1), x, y + 4, "#fff0d8");
        c.fillStyle = "#0b1314";
        c.fillRect(x - 14, y - 17, 28, 3);
        c.fillStyle = hit?.[2] ? "#ff7e6b" : "#e4b370";
        c.fillRect(
          x - 14,
          y - 17,
          (28 * hp) / Math.max(1, frames[0].mobs[j][2]),
          3,
        );
      });
      for (let i = 1; i <= 24; i++) {
        const t = frames[frame - i];
        if (t)
          ring(
            t.p[0] * z,
            t.p[1] * z,
            2,
            "transparent",
            "rgba(126,230,197," + (25 - i) / 40 + ")",
          );
      }
      const [x, y] = a.p.map((k) => k * z);
      c.save();
      c.translate(x, y);
      c.rotate(a.yaw);
      c.shadowBlur = 10;
      c.shadowColor = "#68dbbe";
      c.fillStyle = "#9ff6d8";
      c.beginPath();
      c.moveTo(16, 0);
      c.lineTo(-10, -10);
      c.lineTo(-6, 0);
      c.lineTo(-10, 10);
      c.closePath();
      c.fill();
      c.restore();
      label("YOU", x, y + 26, "#9ff6d8");
    }
    paint();
    const ro = new ResizeObserver(paint);
    ro.observe(el);
    return () => ro.disconnect();
  }, [trace, frame, zone]);
  return <canvas aria-label="Top-down simulated battle" ref={ref} />;
}
