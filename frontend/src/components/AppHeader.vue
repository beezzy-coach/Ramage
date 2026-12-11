<template>
  <header class="header">
    <RouterLink to="/" class="brand">🐦 Ramage</RouterLink>
    <nav>
      <RouterLink to="/">Carte des capteurs</RouterLink>
      <!-- TODO: À implémenter par le développeur (RAM-015) — lien vers la page « Comprendre les indices » -->
    </nav>
  </header>
</template>

<style scoped>
.header { display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1.5rem; background: #fff; border-bottom: 1px solid var(--line); }
.brand { font-weight: 700; font-size: 1.2rem; text-decoration: none; color: var(--ink); }
nav { display: flex; gap: 1rem; }
nav a { text-decoration: none; }
nav a.router-link-exact-active { font-weight: 600; }
</style>
