<script setup lang="ts">
import { TriangleAlert } from "@lucide/vue";
import { useColorMode, useEventListener } from "@vueuse/core";
import { computed } from "vue";
import { RouterLink, RouterView } from "vue-router";
import AppHeader from "@/components/app/AppHeader.vue";
import ProfileDialogs from "@/components/profiles/ProfileDialogs.vue";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { useDriver } from "@/composables/useDriver";
import { useEmulation } from "@/composables/useEmulation";

const mode = useColorMode();
const { status } = useEmulation();
const { driver } = useDriver();
const needsDriver = computed(() => driver.value && driver.value.state !== "ready");

// The menu of the web view offers things like "Reload". Text fields keep theirs.
useEventListener(document, "contextmenu", (event) => {
  if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
});
</script>

<template>
  <TooltipProvider :delay-duration="300">
    <div class="flex h-full flex-col">
      <AppHeader />
      <main class="min-h-0 flex-1 overflow-y-auto">
        <div class="mx-auto flex max-w-6xl flex-col gap-5 px-6 py-5">
          <Alert v-if="status.error" variant="destructive">
            <TriangleAlert />
            <AlertTitle>The controllers are off</AlertTitle>
            <AlertDescription>
              <p>{{ status.error }}</p>
              <Button v-if="needsDriver" as-child size="sm" variant="outline" class="mt-1">
                <RouterLink :to="{ name: 'settings' }">Open Settings</RouterLink>
              </Button>
            </AlertDescription>
          </Alert>
          <RouterView />
        </div>
      </main>
    </div>
    <ProfileDialogs />
    <Toaster position="bottom-right" :theme="mode === 'dark' ? 'dark' : 'light'" />
  </TooltipProvider>
</template>
