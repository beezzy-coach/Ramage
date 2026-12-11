import { createRouter, createWebHistory } from "vue-router";
import HomePage from "./pages/HomePage.vue";
import SensorPage from "./pages/SensorPage.vue";
import RecordingPage from "./pages/RecordingPage.vue";

export const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    { path: "/", component: HomePage },
    { path: "/capteurs/:id", component: SensorPage, props: true },
    { path: "/enregistrements/:id", component: RecordingPage, props: true },
    // TODO: À implémenter par le développeur (RAM-001) — page 404 « Pas un bruit ici… »
  ],
});
