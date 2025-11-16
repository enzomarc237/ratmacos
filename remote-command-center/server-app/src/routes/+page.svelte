<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { listen } from '@tauri-apps/api/event';

  let logs: string[] = [];
  let unlisten: () => void;

  onMount(async () => {
    unlisten = await listen<any>('log-message', (event) => {
      logs = [...logs, event.payload.message];
    });
  });

  onDestroy(() => {
    if (unlisten) {
      unlisten();
    }
  });
</script>

<main class="container">
  <h1>Server Logs</h1>
  <ul>
    {#each logs as log}
      <li>{log}</li>
    {/each}
  </ul>
</main>

<style>
  .container {
    padding: 2rem;
  }
</style>
