<script>
  // Dashboard — Main view showing connected iPod info, storage, actions
  
  export let devices = [];
  export let selectedDevice = null;
  
  $: active = devices.length > 0 ? (selectedDevice || devices[0]) : null;
  $: usedBytes = active?.capacity - active?.remain_capacity ?? 0;
  $: percent = active && active.capacity > 0 
    ? Math.round((usedBytes / active.capacity) * 100) 
    : 0;

  function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + units[i];
  }

  function capitalize(s) {
    return s.charAt(0).toUpperCase() + s.slice(1);
  }
</script>

<div class="dashboard">
  <!-- Header -->
  <div class="dashboard-header">
    <h1>Dashboard</h1>
    <p class="subtitle">{devices.length} device{devices.length !== 1 ? 's' : ''} connected</p>
  </div>

  {#if devices.length === 0}
    <!-- Empty State -->
    <div class="empty-state">
      <div class="empty-icon">🎧</div>
      <h3>No iPod detected</h3>
      <p>Connect your iPod and click Refresh to get started.</p>
      <button class="btn btn-primary" on:click={() => $dispatch('refresh')}>
        🔄 Refresh Devices
      </button>
    </div>
  {:else}
    <!-- Device Selection Cards -->
    <div class="device-grid">
      {#each devices as device (device.id)}
        <div 
          class={`device-card ${active?.id === device.id ? 'selected' : ''}`}
          on:click={() => /* would set selectedDevice */}
        >
          <div class="device-icon">
            <span class="emoji">📱</span>
          </div>
          <div class="device-info">
            <h3>{device.model}</h3>
            <p class="serial">SN: {device.serial_number.substring(0, 12)}…</p>
            <p class="capacity">{formatBytes(device.capacity)}</p>
          </div>
        </div>
      {/each}
    </div>

    <!-- Selected Device Details -->
    {#if active}
      <div class="device-detail">
        <!-- Storage -->
        <div class="card storage-card">
          <h3>💾 Storage</h3>
          
          <div class="storage-bar">
            <div class="bar-fill" style="width: {percent}%"></div>
          </div>
          
          <div class="storage-stats">
            <span>Used: <strong>{formatBytes(usedBytes)}</strong></span>
            <span>Free: <strong class="free">{formatBytes(active.remain_capacity)}</strong></span>
          </div>
          
          <progress value={percent} max="100"></progress>
        </div>

        <!-- Info Grid -->
        <div class="info-grid">
          <div class="info-item">
            <label>Model</label>
            <span>{active.model}</span>
          </div>
          <div class="info-item">
            <label>Color</label>
            <span>{capitalize(active.color)}</span>
          </div>
          <div class="info-item">
            <label>Serial</label>
            <span class="mono">{active.serial_number}</span>
          </div>
          <div class="info-item">
            <label>Thai Support</label>
            <span>{active.support_thai_lang ? '✅' : '❌'}</span>
          </div>
          <div class="info-item">
            <label>TTS Support</label>
            <span>{active.support_tts ? '✅' : '❌'}</span>
          </div>
          <div class="info-item">
            <label>Release Year</label>
            <span>{active.year}</span>
          </div>
        </div>

        <!-- Quick Actions -->
        <div class="actions-card">
          <h3>⚡ Quick Actions</h3>
          <div class="action-buttons">
            <button class="btn btn-secondary" on:click={() => console.log('Scan music...')}>
              🔍 Scan Music
            </button>
            <button class="btn btn-secondary" on:click={() => console.log('Update info...')}>
              🔄 Update Info
            </button>
            <button class="btn btn-outline" on:click={() => console.log('Sync...')}>
              📤 Sync Files
            </button>
          </div>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .dashboard { max-width: 960px; margin: 0 auto; }
  
  .dashboard-header { margin-bottom: 24px; }
  .dashboard-header h1 { font-size: 24px; font-weight: 700; margin: 0 0 4px; }
  .subtitle { color: var(--text-muted); margin: 0; }
  
  .empty-state { text-align: center; padding: 80px 20px; }
  .empty-icon { font-size: 64px; margin-bottom: 16px; }
  .empty-state h3 { margin: 0 0 8px; font-size: 18px; }
  .empty-state p { color: var(--text-muted); margin-bottom: 20px; }
  
  .device-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 12px;
    margin-bottom: 24px;
  }
  
  .device-card {
    background: var(--card-bg);
    border: 2px solid transparent;
    border-radius: 12px;
    padding: 16px;
    cursor: pointer;
    transition: all 0.15s ease;
  }
  
  .device-card:hover {
    border-color: var(--border-color);
    transform: translateY(-2px);
  }
  
  .device-card.selected {
    border-color: var(--accent-color);
  }
  
  .device-icon { font-size: 32px; margin-bottom: 8px; }
  .device-info h3 { font-size: 14px; margin: 0 0 4px; }
  .device-info .serial { font-size: 12px; color: var(--text-muted); font-family: monospace; margin: 0 0 2px; }
  .device-info .capacity { font-size: 13px; font-weight: 600; margin: 0; }
  
  .device-detail { display: flex; flex-direction: column; gap: 16px; }
  
  .card { background: var(--card-bg); border-radius: 12px; padding: 20px; }
  .card h3 { margin: 0 0 16px; font-size: 16px; }
  
  .storage-bar {
    height: 8px;
    background: var(--surface);
    border-radius: 4px;
    overflow: hidden;
    margin-bottom: 12px;
  }
  
  .bar-fill {
    height: 100%;
    background: linear-gradient(90deg, #6366f1, #8b5cf6);
    border-radius: 4px;
    transition: width 0.3s ease;
  }
  
  .storage-stats {
    display: flex;
    justify-content: space-between;
    margin-bottom: 8px;
    font-size: 13px;
  }
  
  .storage-stats .free { color: #4ade80; }
  
  progress {
    width: 100%;
    height: 6px;
    -webkit-appearance: none;
    appearance: none;
    border-radius: 3px;
    margin-top: 8px;
  }
  
  progress::-webkit-progress-bar { background: var(--surface); }
  progress::-webkit-progress-value { background: linear-gradient(90deg, #6366f1, #8b5cf6); border-radius: 3px; }
  
  .info-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
  }
  
  .info-item {
    background: var(--surface);
    padding: 12px;
    border-radius: 8px;
  }
  
  .info-item label {
    display: block;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-muted);
    margin-bottom: 4px;
  }
  
  .info-item span { font-size: 14px; font-weight: 500; }
  .mono { font-family: monospace; font-size: 12px; }
  
  .action-buttons { display: flex; flex-wrap: wrap; gap: 8px; }
  
  .btn {
    padding: 8px 16px;
    border: none;
    border-radius: 8px;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.15s ease;
    font-weight: 500;
  }
  
  .btn-primary { background: var(--accent-color); color: white; }
  .btn-primary:hover { opacity: 0.9; }
  .btn-secondary { background: var(--hover-bg); color: var(--text-primary); }
  .btn-secondary:hover { background: var(--surface-hover); }
  .btn-outline { background: transparent; border: 1px solid var(--border-color); color: var(--text-secondary); }
  .btn-outline:hover { border-color: var(--accent-color); color: var(--accent-color); }
</style>
