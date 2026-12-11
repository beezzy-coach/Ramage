<script setup lang="ts">
import { DEMO } from "../lib/api";
defineProps<{ show: boolean }>();
</script>

<template>
  <p v-if="show" class="notice">
    <template v-if="DEMO">Version de démonstration : les capteurs et les sons sont fictifs.</template>
    <template v-else>⚠️ L'API ne répond pas : données factices affichées. Lancez <code>docker compose up</code>.</template>
  </p>
</template>

<style scoped>
.notice { background: #fff8e1; border: 1px solid #ffe082; border-radius: 8px; padding: 0.5rem 0.75rem; font-size: 0.9rem; }
</style>
