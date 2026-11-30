import { useEffect, useMemo, useRef, useState } from "react";
import { scaleLinear } from "d3-scale";
import { area, curveLinear, curveStepAfter, line } from "d3-shape";
import type { FloorPoint } from "../derive/timeline";
import { roomName } from "../derive/names";

// Series labels sit in their own column, left of the y ticks.
const LABEL_W = 92;
const LEFT = LABEL_W + 44;
const RIGHT = 12;
const ROW_H = 58;
const GAP = 14;
const TOP = 14;

function niceMax(n: number): number {
  if (n <= 0) return 1;
  const p = 10 ** Math.floor(Math.log10(n));
  return Math.ceil(n / p) * p;
}

function compact(n: number): string {
  if (n >= 1e6) return `${(n / 1e6).toFixed(n >= 1e7 ? 0 : 1)}M`;
  if (n >= 1e4) return `${Math.round(n / 1e3)}K`;
  return String(n);
}

type Series = { label: string; value: (p: FloorPoint) => number; second?: (p: FloorPoint) => number; secondLabel?: string; step?: boolean; area?: boolean };

/** HP, gold and deck size per floor: small multiples on one floor axis (never two y-scales). */
export default function Timeline({ points, selected, onSelect, hpInvalid }: { points: FloorPoint[]; selected: number; onSelect: (i: number) => void; hpInvalid: boolean }) {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(800);
  const [hover, setHover] = useState<number | null>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    setWidth(Math.max(320, el.clientWidth - 24));
    const ro = new ResizeObserver(([e]) => setWidth(Math.max(320, e.contentRect.width)));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const series: Series[] = useMemo(
    () => [
      // A huge HP pool (an augment) flattens the HP line: show what each floor's fights cost instead.
      hpInvalid
        ? { label: "Damage taken", value: (p) => p.taken, area: true, step: true }
        : { label: "HP", value: (p) => p.hp, second: (p) => p.maxHp, secondLabel: "max", area: true },
      { label: "Gold", value: (p) => p.gold },
      { label: "Deck", value: (p) => p.deck, step: true },
    ],
    [hpInvalid],
  );
  const n = points.length;
  const x = scaleLinear().domain([0, Math.max(1, n - 1)]).range([LEFT, width - RIGHT]);
  const height = TOP + series.length * (ROW_H + GAP) + 14;
  const acts = points.filter((p, i) => i > 0 && p.act !== points[i - 1].act);

  const pick = (ev: React.MouseEvent<SVGRectElement>) => {
    const r = (ev.currentTarget as SVGRectElement).getBoundingClientRect();
    const i = Math.round(x.invert(ev.clientX - r.left + LEFT));
    return Math.min(n - 1, Math.max(0, i));
  };
  const hp = hover !== null ? points[hover] : null;

  return (
    <div className="timeline" ref={ref}>
      <svg width={width} height={height}>
        {acts.map((p) => (
          <g key={p.i}>
            <line className="actline" x1={x(p.i - 0.5)} x2={x(p.i - 0.5)} y1={TOP - 6} y2={height - 14} />
            <text className="tick" x={x(p.i - 0.5) + 4} y={TOP - 4}>
              act {p.act}
            </text>
          </g>
        ))}
        {series.map((s, k) => {
          const top = TOP + k * (ROW_H + GAP);
          const max = niceMax(Math.max(...points.map((p) => Math.max(s.value(p), s.second ? s.second(p) : 0))));
          const y = scaleLinear().domain([0, max]).range([top + ROW_H, top]);
          // Per-floor values: straight segments (a smooth curve would invent values between floors).
          const curve = s.step ? curveStepAfter : curveLinear;
          const ln = line<FloorPoint>().x((p) => x(p.i)).y((p) => y(s.value(p))).curve(curve);
          const ar = area<FloorPoint>().x((p) => x(p.i)).y0(y(0)).y1((p) => y(s.value(p))).curve(curve);
          const ln2 = s.second ? line<FloorPoint>().x((p) => x(p.i)).y((p) => y(s.second!(p))).curve(curve) : null;
          const sel = points[selected];
          return (
            <g key={s.label}>
              <line className="gridline" x1={LEFT} x2={width - RIGHT} y1={y(0)} y2={y(0)} />
              <line className="gridline" x1={LEFT} x2={width - RIGHT} y1={y(max)} y2={y(max)} />
              <text className="series-label" x={0} y={top + 9}>
                {s.label}
              </text>
              {s.secondLabel && (
                <text className="tick" x={0} y={top + 22}>
                  <tspan>gray line: {s.secondLabel}</tspan>
                </text>
              )}
              <text className="tick" x={LEFT - 6} y={y(max) + 3} textAnchor="end">
                {compact(max)}
              </text>
              <text className="tick" x={LEFT - 6} y={y(0) + 3} textAnchor="end">
                0
              </text>
              {s.area && <path className="area" d={ar(points) ?? ""} />}
              {ln2 && <path className="line secondary" d={ln2(points) ?? ""} />}
              <path className="line" d={ln(points) ?? ""} />
              {sel && <circle className="dot" cx={x(sel.i)} cy={y(s.value(sel))} r={4} />}
              {hp && <circle className="dot" cx={x(hp.i)} cy={y(s.value(hp))} r={4} />}
            </g>
          );
        })}
        {/* Floor axis: fights marked under it (red for the one lost). */}
        {points.map((p) =>
          p.fight ? <rect key={p.i} className={`fightmark${p.fight === "loss" ? " loss" : ""}`} x={x(p.i) - 1.5} y={height - 12} width={3} height={p.room === "Boss" || p.room === "Elite" ? 8 : 5} rx={1} /> : null,
        )}
        <line className="selected" x1={x(selected)} x2={x(selected)} y1={TOP - 4} y2={height - 14} />
        {hover !== null && <line className="cursor" x1={x(hover)} x2={x(hover)} y1={TOP - 4} y2={height - 14} />}
        <rect
          x={LEFT}
          y={0}
          width={Math.max(0, width - LEFT - RIGHT)}
          height={height}
          fill="transparent"
          style={{ cursor: "pointer" }}
          onMouseMove={(e) => setHover(pick(e))}
          onMouseLeave={() => setHover(null)}
          onClick={(e) => onSelect(pick(e))}
        />
      </svg>
      {hp && (
        <div className="tooltip" style={{ left: Math.min(width - 170, x(hp.i) + 24), top: 8 }}>
          <div>
            <b className="num">Floor {hp.floor}</b> <span className="dim">{roomName(hp.room)}</span>
            {hp.fight && <span className={hp.fight === "loss" ? "bad" : "dim"}> · fight {hp.fight}</span>}
          </div>
          {hpInvalid ? (
            <div className="row num" title="Unblocked damage taken in this floor's fights (HP is not comparable: an augment)">
              <span className="dim">Damage taken</span>
              <span>{hp.taken}</span>
            </div>
          ) : (
            <div className="row num">
              <span className="dim">HP</span>
              <span>
                {hp.hp}/{hp.maxHp}
              </span>
            </div>
          )}
          <div className="row num">
            <span className="dim">Gold</span>
            <span>{hp.gold}</span>
          </div>
          <div className="row num">
            <span className="dim">Deck</span>
            <span>{hp.deck}</span>
          </div>
        </div>
      )}
    </div>
  );
}
