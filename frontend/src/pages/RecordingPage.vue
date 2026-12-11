<script setup lang="ts">
import { onMounted, ref } from "vue";
import SpectrogramView from "../components/SpectrogramView.vue";
import MockDataNotice from "../components/MockDataNotice.vue";
import { api } from "../lib/api";
import { formatDateTime, formatHz, formatIndex } from "../lib/format";
import type { RecordingDetail, SpectrogramImage } from "../types/api";

const props = defineProps<{ id: string }>();
const recording = ref<RecordingDetail | null>(null);
const image = ref<SpectrogramImage | null>(null);
const mock = ref(false);

onMounted(async () => {
  const id = Number(props.id);
  const [r, s] = await Promise.all([api.recording(id), api.spectrogram(id, 800, 160)]);
  recording.value = r.data;
  image.value = s.data;
  mock.value = r.mock || s.mock;
});
</script>

<template>
  <MockDataNotice :show="mock" />
  <template v-if="recording">
    <p><RouterLink :to="`/capteurs/${recording.sensorId}`">← Retour au capteur</RouterLink></p>
    <h1>Enregistrement du {{ formatDateTime(recording.recordedAt) }}</h1>

    <SpectrogramView v-if="image" :image="image" :events="recording.events" />
    <audio v-if="recording.hasAudio && !mock" :src="api.audioUrl(recording.id)" controls class="player"></audio>
    <!-- TODO: À implémenter par le développeur (RAM-018) — curseur de lecture qui avance sur le spectrogramme -->

    <div class="grid indices">
      <div class="card"><span class="muted">ACI</span><strong>{{ formatIndex(recording.aci) }}</strong></div>
      <div class="card"><span class="muted">NDSI</span><strong>{{ formatIndex(recording.ndsi, 2) }}</strong></div>
      <div class="card"><span class="muted">Événements</span><strong>{{ recording.eventCount }}</strong></div>
    </div>

    <section class="card">
      <h2>Événements sonores</h2>
      <table v-if="recording.events.length">
        <thead><tr><th>Début</th><th>Durée</th><th>Fréquence dominante</th></tr></thead>
        <tbody>
          <tr v-for="(e, i) in recording.events" :key="i">
            <td>{{ e.startS.toFixed(1).replace(".", ",") }} s</td>
            <td>{{ ((e.endS - e.startS) * 1000).toFixed(0) }} ms</td>
            <td>{{ formatHz(e.peakHz) }}</td>
          </tr>
        </tbody>
      </table>
      <p v-else class="muted">Aucun événement détecté.</p>
    </section>
  </template>
</template>

<style scoped>
.player { width: 100%; margin: 1rem 0; }
.indices { margin: 1rem 0; }
.indices .card { display: flex; flex-direction: column; gap: 0.25rem; }
.indices strong { font-size: 1.6rem; }
</style>
