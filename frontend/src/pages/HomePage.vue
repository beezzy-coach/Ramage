<script setup lang="ts">
import { onMounted, ref } from "vue";
import SensorMap from "../components/SensorMap.vue";
import MockDataNotice from "../components/MockDataNotice.vue";
import { api } from "../lib/api";
import { habitatLabel, timeAgo, formatIndex } from "../lib/format";
import type { Sensor } from "../types/api";

const sensors = ref<Sensor[]>([]);
const mock = ref(false);
const loading = ref(true);

onMounted(async () => {
  const res = await api.sensors();
  sensors.value = res.data;
  mock.value = res.mock;
  loading.value = false;
});
</script>

<template>
  <h1>Écouter la nature, capteur par capteur</h1>
  <p class="muted">
    Des enregistreurs posés dans les bois, les parcs et les jardins captent le paysage sonore.
    Ramage y repère les chants et calcule des indices de biodiversité sonore.
  </p>
  <MockDataNotice :show="mock" />

  <p v-if="loading">Chargement…</p>
  <template v-else>
    <SensorMap :sensors="sensors" />
    <h2>Capteurs</h2>
    <div class="grid">
      <RouterLink v-for="s in sensors" :key="s.id" :to="`/capteurs/${s.id}`" class="card sensor">
        <strong>{{ s.name }}</strong>
        <span class="tag">{{ habitatLabel(s.habitat) }}</span>
        <span class="muted">ACI 24 h : {{ formatIndex(s.aci24h) }}</span>
        <span class="muted">Dernier son : {{ timeAgo(s.lastRecordingAt) }}</span>
      </RouterLink>
    </div>
  </template>
</template>

<style scoped>
.sensor { display: flex; flex-direction: column; gap: 0.35rem; text-decoration: none; color: inherit; }
.sensor:hover { border-color: var(--green); }
.tag { align-self: flex-start; }
</style>
