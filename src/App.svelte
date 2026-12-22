<script lang="ts">
  import { onMount } from 'svelte';
  import Sidebar from './components/Sidebar.svelte';
  import Dashboard from './components/Dashboard.svelte';
  import Shop from './components/Shop.svelte';
  import Usage from './components/Usage.svelte';
  import { activeTab, deviceList } from './stores/index.svelte';
  import type { IpodDevice } from './stores/devices.svelte';
  
  // Svelte 5 runes: props come from $props(), not `export let`
  let { selectedDevice = null }: { selectedDevice?: IpodDevice | null } = $props();

  function handleRefresh() {
    // Would call tauri::invoke('refresh_devices') here
    console.log('🔄 Refreshing devices...');
  }

  function handleAbout() {
    alert('PodBox v0.1.0\nModern iPod management — Rust + Tauri + Svelte.\nMIT License.');
  }

  function handleDrop(event) {
    event.preventDefault();
    const files = Array.from(event.dataTransfer.files);
    console.log('📁 Dropped:', files.map(f => f.name).join(', '));
  }
</script>

<div class="app-layout">
  <Sidebar activeTab={activeTab} />

  <main class="main-content" on:dragover|preventDefault on:drop={handleDrop}>
    {#if $activeTab === 'dashboard'}
      <Dashboard devices={$deviceList} selectedDevice={selectedDevice} onrefresh={handleRefresh} />
    {:else if $activeTab === 'shop'}
      <Shop />
    {:else if $activeTab === 'usage'}
      <Usage />
    {/if}
  </main>
</div>

<style>
  .app-layout { display: flex; height: 100vh; overflow: hidden; }
  .main-content { flex: 1; padding: 24px; overflow-y: auto; background: var(--bg-primary); }
</style>
