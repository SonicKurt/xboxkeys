import { createRouter, createWebHashHistory } from "vue-router";
import PlayerView from "@/views/PlayerView.vue";
import ProfilesView from "@/views/ProfilesView.vue";
import SettingsView from "@/views/SettingsView.vue";

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/players/:slot([1-4])",
      name: "player",
      component: PlayerView,
      props: (route) => ({ index: Number(route.params.slot) - 1 }),
    },
    { path: "/profiles", name: "profiles", component: ProfilesView },
    { path: "/settings", name: "settings", component: SettingsView },
    { path: "/:rest(.*)*", redirect: "/players/1" },
  ],
});
