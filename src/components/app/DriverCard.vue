<script setup lang="ts">
import { HardDriveDownload, LoaderCircle, RefreshCw, Trash2, TriangleAlert } from "@lucide/vue";
import { computed, ref } from "vue";
import { Alert, AlertDescription } from "@/components/ui/alert";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { useDriver } from "@/composables/useDriver";

const { driver, step, needsRestart, refresh, install, uninstall } = useDriver();
const isAsking = ref(false);

const state = computed(() => {
  switch (driver.value?.state) {
    case "ready":
      return "Ready";
    case "notResponding":
      return "Not responding";
    case "notInstalled":
      return "Not installed";
    default:
      return "Checking";
  }
});

const progress = computed(() => {
  switch (step.value) {
    case "installing":
      return "Installing. Windows asks for your permission.";
    case "uninstalling":
      return "Uninstalling. Windows asks for your permission.";
    default:
      return null;
  }
});
</script>

<template>
  <Card>
    <CardHeader>
      <CardTitle>Controller driver</CardTitle>
      <CardDescription>
        ViGEmBus makes the virtual Xbox controllers. The app cannot work without it. Its installer comes with xboxkeys, so this needs no internet.
      </CardDescription>
      <CardAction>
        <Badge :variant="driver?.state === 'ready' ? 'default' : 'secondary'">
          {{ state }}<template v-if="driver?.version"> · {{ driver.version }}</template>
        </Badge>
      </CardAction>
    </CardHeader>
    <CardContent class="grid gap-4">
      <Alert v-if="needsRestart">
        <TriangleAlert />
        <AlertDescription>Restart Windows to finish.</AlertDescription>
      </Alert>
      <Alert v-else-if="driver?.state === 'notResponding' && !step">
        <TriangleAlert />
        <AlertDescription>
          The driver is installed but does not answer. Restart Windows. If that does not help, uninstall the
          driver and install it again.
        </AlertDescription>
      </Alert>
      <p v-if="progress" class="text-muted-foreground flex items-center gap-2 text-sm" role="status">
        <LoaderCircle class="size-4 animate-spin" />{{ progress }}
      </p>
      <div v-else class="flex gap-2">
        <Button v-if="driver?.state === 'notInstalled'" @click="install"><HardDriveDownload />Install driver</Button>
        <Button v-else-if="driver" variant="outline" @click="isAsking = true"><Trash2 />Uninstall driver</Button>
        <Button variant="ghost" @click="refresh"><RefreshCw />Check again</Button>
      </div>
    </CardContent>
  </Card>

  <AlertDialog v-model:open="isAsking">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Uninstall the controller driver?</AlertDialogTitle>
        <AlertDialogDescription>
          The controllers stop, and xboxkeys cannot start them until you install the driver again. Other apps, such
          as DS4Windows, may use the same driver and would stop working too.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Cancel</AlertDialogCancel>
        <AlertDialogAction :class="buttonVariants({ variant: 'destructive' })" @click="uninstall">
          Uninstall
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
