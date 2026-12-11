<script setup lang="ts">
import AppHeader from "./components/AppHeader.vue";
</script>

<template>
  <AppHeader />
  <main class="container">
    <RouterView />
  </main>
  <footer class="footer">Ramage · projet open source · sons et données sous licence ouverte</footer>
</template>
