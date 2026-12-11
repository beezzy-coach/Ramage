<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRouter } from "vue-router";
import maplibregl from "maplibre-gl";
import type { Sensor } from "../types/api";

const props = defineProps<{ sensors: Sensor[] }>();
const router = useRouter();
const el = ref<HTMLDivElement | null>(null);
let map: maplibregl.Map | null = null;
let markers: maplibregl.Marker[] = [];

/** Fond de carte OpenStreetMap (tuiles raster, sans clé d'API). */
const OSM_STYLE: maplibregl.StyleSpecification = {
  version: 8,
  sources: {
    osm: {
      type: "raster",
      tiles: ["https://tile.openstreetmap.org/{z}/{x}/{y}.png"],
      tileSize: 256,
      attribution: "© contributeurs OpenStreetMap",
    },
  },
  layers: [{ id: "osm", type: "raster", source: "osm" }],
};

function drawMarkers() {
  if (!map) return;
  markers.forEach((m) => m.remove());
  markers = props.sensors.map((s) => {
    const dot = document.createElement("button");
    dot.className = "sensor-dot";
    dot.title = s.name;
    // TODO: À implémenter par le développeur (RAM-003) — colorer le point selon l'ACI des dernières 24 h
    // (gris si pas d'enregistrement depuis 24 h) et ajouter une légende sous la carte.
    dot.addEventListener("click", () => router.push(`/capteurs/${s.id}`));
    return new maplibregl.Marker({ element: dot }).setLngLat([s.longitude, s.latitude]).addTo(map!);
  });
  if (props.sensors.length > 0) {
    const bounds = new maplibregl.LngLatBounds();
    props.sensors.forEach((s) => bounds.extend([s.longitude, s.latitude]));
    map.fitBounds(bounds, { padding: 60, maxZoom: 13, duration: 0 });
  }
}

onMounted(() => {
  map = new maplibregl.Map({ container: el.value!, style: OSM_STYLE, center: [1.44, 43.6], zoom: 11 });
  map.addControl(new maplibregl.NavigationControl(), "top-right");
  map.on("load", drawMarkers);
});
watch(() => props.sensors, drawMarkers);
onBeforeUnmount(() => map?.remove());
</script>

<template>
  <div ref="el" class="map" role="region" aria-label="Carte des capteurs"></div>
</template>

<style scoped>
.map { height: 420px; border-radius: 12px; border: 1px solid var(--line); overflow: hidden; }
:deep(.sensor-dot) { width: 18px; height: 18px; border-radius: 50%; border: 3px solid #fff; background: var(--green); box-shadow: 0 1px 4px rgba(0, 0, 0, 0.4); cursor: pointer; padding: 0; }
</style>
