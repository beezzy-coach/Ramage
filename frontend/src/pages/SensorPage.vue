<script setup lang="ts">
import { onMounted, ref } from "vue";
import DailyChart from "../components/DailyChart.vue";
import MockDataNotice from "../components/MockDataNotice.vue";
import { api } from "../lib/api";
import { formatDateTime, formatIndex, habitatLabel } from "../lib/format";
import type { DailyIndices, Recording, Sensor } from "../types/api";

const props = defineProps<{ id: string }>();
const sensor = ref<Sensor | null>(null);
const daily = ref<DailyIndices[]>([]);
const recordings = ref<Recording[]>([]);
const mock = ref(false);

onMounted(async () => {
  const id = Number(props.id);
  // TODO: À implémenter par le développeur (RAM-012) — sélecteur de période (7 / 14 / 30 jours) qui recharge la courbe
  const [s, d, r] = await Promise.all([api.sensor(id), api.daily(id, 14), api.recordings(id, 20)]);
  sensor.value = s.data;
  daily.value = d.data;
  recordings.value = r.data;
  mock.value = s.mock || d.mock || r.mock;
});
</script>

<template>
  <p><RouterLink to="/">← Tous les capteurs</RouterLink></p>
  <MockDataNotice :show="mock" />
  <template v-if="sensor">
    <h1>{{ sensor.name }}</h1>
    <p><span class="tag">{{ habitatLabel(sensor.habitat) }}</span></p>

    <section class="card">
      <h2>Complexité acoustique (ACI), 14 derniers jours</h2>
      <DailyChart :days="daily" />
    </section>

    <section class="card section">
      <h2>Derniers enregistrements</h2>
      <table>
        <thead>
          <tr><th>Date</th><th>ACI</th><th>Événements</th><th></th></tr>
        </thead>
        <tbody>
          <tr v-for="r in recordings" :key="r.id">
            <td>{{ formatDateTime(r.recordedAt) }}</td>
            <td>{{ formatIndex(r.aci) }}</td>
            <td>{{ r.eventCount }}</td>
            <td>
              <RouterLink v-if="r.hasAudio" :to="`/enregistrements/${r.id}`">Écouter</RouterLink>
              <span v-else class="muted">indices seuls</span>
            </td>
          </tr>
        </tbody>
      </table>
    </section>
  </template>
</template>

<style scoped>
.section { margin-top: 1rem; }
</style>
