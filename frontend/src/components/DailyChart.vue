<script setup lang="ts">
import { computed } from "vue";
import type { DailyIndices } from "../types/api";
import { formatDay, formatIndex } from "../lib/format";

/** Courbe de l'ACI moyen par jour, en SVG pur (pas de bibliothèque de graphiques). */
const props = defineProps<{ days: DailyIndices[] }>();

const W = 640;
const H = 220;
const PAD = { left: 48, right: 12, top: 12, bottom: 28 };

const points = computed(() => props.days.filter((d) => d.aciAvg !== null));
const range = computed(() => {
  const values = points.value.map((d) => d.aciAvg as number);
  const min = Math.min(...values);
  const max = Math.max(...values);
  const pad = (max - min) * 0.1 || 10;
  return { min: min - pad, max: max + pad };
});

function x(i: number): number {
  const n = Math.max(points.value.length - 1, 1);
  return PAD.left + (i / n) * (W - PAD.left - PAD.right);
}
function y(v: number): number {
  const { min, max } = range.value;
  return PAD.top + (1 - (v - min) / (max - min)) * (H - PAD.top - PAD.bottom);
}
const path = computed(() => points.value.map((d, i) => `${i === 0 ? "M" : "L"}${x(i).toFixed(1)},${y(d.aciAvg as number).toFixed(1)}`).join(" "));

// TODO: À implémenter par le développeur (RAM-010) — ajouter la courbe du NDSI (axe de droite, de -1 à 1)
// et une légende, une fois RAM-005 terminé.
</script>

<template>
  <p v-if="points.length < 2" class="muted">Pas encore assez de données pour tracer une courbe.</p>
  <svg v-else :viewBox="`0 0 ${W} ${H}`" class="chart" role="img" aria-label="ACI moyen par jour">
    <line :x1="PAD.left" :x2="W - PAD.right" :y1="H - PAD.bottom" :y2="H - PAD.bottom" class="axis" />
    <text :x="PAD.left - 6" :y="y(range.max) + 4" text-anchor="end" class="label">{{ formatIndex(range.max) }}</text>
    <text :x="PAD.left - 6" :y="y(range.min)" text-anchor="end" class="label">{{ formatIndex(range.min) }}</text>
    <path :d="path" class="line" />
    <g v-for="(d, i) in points" :key="d.day">
      <circle :cx="x(i)" :cy="y(d.aciAvg as number)" r="3" class="dot">
        <title>{{ formatDay(d.day) }} : ACI {{ formatIndex(d.aciAvg) }}, {{ d.events ?? 0 }} événements</title>
      </circle>
      <text v-if="i % 2 === 0" :x="x(i)" :y="H - 8" text-anchor="middle" class="label">{{ formatDay(d.day) }}</text>
    </g>
  </svg>
</template>

<style scoped>
.chart { width: 100%; height: auto; }
.axis { stroke: var(--line); }
.line { fill: none; stroke: var(--green); stroke-width: 2; }
.dot { fill: var(--green); }
.label { font-size: 11px; fill: var(--muted); }
</style>
