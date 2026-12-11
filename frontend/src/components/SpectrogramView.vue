<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import type { SoundEvent, SpectrogramImage } from "../types/api";
import { formatHz } from "../lib/format";

const props = defineProps<{ image: SpectrogramImage; events: SoundEvent[] }>();
const canvas = ref<HTMLCanvasElement | null>(null);

/** Palette « nuit → feuillage » : 0 = presque noir, 255 = vert clair. */
function color(v: number): [number, number, number] {
  const t = v / 255;
  return [Math.round(20 + 180 * t * t), Math.round(25 + 230 * t), Math.round(30 + 90 * t)];
}

function draw() {
  const c = canvas.value;
  if (!c) return;
  const { width, height, pixels } = props.image;
  c.width = width;
  c.height = height;
  const ctx = c.getContext("2d")!;
  const img = ctx.createImageData(width, height);
  pixels.forEach((v, i) => {
    const [r, g, b] = color(v);
    img.data.set([r, g, b, 255], i * 4);
  });
  ctx.putImageData(img, 0, 0);
  // TODO: À implémenter par le développeur (RAM-007) — encadrer chaque événement (props.events) sur l'image,
  // et surligner l'événement survolé dans la liste de la page.
}

onMounted(draw);
watch(() => props.image, draw);
</script>

<template>
  <figure class="spectro">
    <div class="frame">
      <span class="axis top">{{ formatHz(image.maxHz) }}</span>
      <canvas ref="canvas" aria-label="Spectrogramme de l'enregistrement"></canvas>
      <span class="axis bottom">0 Hz</span>
    </div>
    <figcaption class="muted">0 s → {{ image.durationS.toFixed(0) }} s · les sons graves sont en bas, les aigus en haut</figcaption>
  </figure>
</template>

<style scoped>
.spectro { margin: 0; }
.frame { position: relative; }
canvas { width: 100%; height: 200px; image-rendering: pixelated; border-radius: 8px; display: block; }
.axis { position: absolute; left: 6px; font-size: 11px; color: #fff; text-shadow: 0 0 3px #000; }
.top { top: 4px; }
.bottom { bottom: 4px; }
figcaption { font-size: 0.85rem; margin-top: 0.25rem; }
</style>
