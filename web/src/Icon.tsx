import {
  Wind,
  Feather,
  TreePine,
  Leaf,
  Swords,
  Tornado,
  Orbit,
  ArrowUpRight,
  Shield,
  Flame,
  Snowflake,
  Sprout,
  Sun,
  ArrowDownRight,
  Target,
  MoveUpRight,
  Mountain,
  CloudLightning,
  RefreshCcw,
  ChevronsRight,
  Crosshair,
} from "lucide-react";
import type { Skill } from "./api";
const glyphs = [
  TreePine,
  Swords,
  Wind,
  Feather,
  Tornado,
  Leaf,
  ArrowUpRight,
  Shield,
  Flame,
  Orbit,
  Snowflake,
  Sprout,
  Sun,
  ArrowDownRight,
  Target,
  MoveUpRight,
  Mountain,
  CloudLightning,
  RefreshCcw,
  ChevronsRight,
  Crosshair,
];
const hues = [
  "#6ddbb0",
  "#e6ae79",
  "#85d8b7",
  "#9be1cd",
  "#80c5f0",
  "#99d979",
  "#f08371",
  "#7bbce4",
  "#eb8557",
  "#bca0fb",
  "#89d6ef",
  "#85cf7a",
  "#f58578",
  "#ecc976",
  "#9cd5a2",
  "#e0a659",
  "#f48b7d",
  "#9ad9f8",
  "#eedca8",
  "#90daac",
  "#e0d1aa",
];
export function Icon({ skill, id }: { skill: Skill; id: number }) {
  const Glyph = glyphs[id] || Wind;
  return (
    <span
      className="glyph"
      style={{ color: hues[id] }}
      title={skill.name + " · " + skill.key}
    >
      <Glyph size="66%" strokeWidth={1.65} />
      {import.meta.env.VITE_LOCAL_ICONS === "1" && (
        <img
          alt=""
          src={"/local-icons/" + skill.code + ".webp"}
          onError={(e) => (e.currentTarget.hidden = true)}
        />
      )}
    </span>
  );
}
