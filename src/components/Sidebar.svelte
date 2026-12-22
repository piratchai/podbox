<script>
  // Sidebar — Navigation component
  // Uses Svelte 5 rungs + two-way binding on activeTab
  
  let { activeTab } = $props();
  
  const navItems = [
    { id: 'dashboard', label: 'Dashboard', icon: '🏠' },
    { id: 'shop', label: 'Shop', icon: '🛍️' },
    { id: 'usage', label: 'Usage', stats: '47', icon: '📊' },
  ];

  const deviceCount = 0; // Would come from store.deviceList.length
  const connected = deviceCount > 0;

  function handleRefresh() {
    console.log('🔄 Refresh USB devices');
  }

  function handleAbout() {
    alert('PodBox v0.1.0\nA modern iPod management suite.\nBuilt with Rust + Tauri.');
  }
</script>

<nav class="sidebar">
  <!-- App Header -->
  <div class="sidebar-header">
    <div class="logo">
      <svg viewBox="0 0 32 32" width="32" height="32" fill="none">
        <circle cx="16" cy="16" r="14" fill="#6366f1"/>
        <circle cx="16" cy="16" r="6" fill="#a5b4fc"/>
      </svg>
    </div>
    <h2>PodBox</h2>
  </div>

  <!-- Navigation Items -->
  <div class="nav-section">
    {#each navItems as item}
      <button
        class={`nav-item {$activeTab === item.id ? 'active' : ''}`}
        on:click={() => $activeTab = item.id}
      >
        <span class="icon">{item.icon}</span>
        <span class="label">{item.label}</span>
        {#if item.stats}
          <span class="badge">{item.stats}</span>
        {/if}
      </button>
    {/each}
  </div>

  <!-- Device Status -->
  <div class="devices-section">
    <h3 class="section-title">Devices</h3>
    <div class="device-status" class:{connected}>
      <span class="dot"></span>
      <span>{deviceCount > 0 ? `${deviceCount} connected` : 'No iPod found'}</span>
    </div>
  </div>

  <!-- Footer Actions -->
  <div class="sidebar-footer">
    <button class="footer-btn" on:click={handleRefresh}>
      <span class="icon">🔄</span>
      <span>Refresh</span>
    </button>
    <button class="footer-btn" on:click={handleAbout}>
      <span class="icon">ℹ️</span>
      <span>About</span>
    </button>
  </div>
</nav>

<style>
  .sidebar {
    width: 220px;
    min-width: 220px;
    background: var(--sidebar-bg);
    border-right: 1px solid var(--border-color);
    display: flex;
    flex-direction: column;
  }

  .sidebar-header {
    padding: 20px 16px;
    display: flex;
    align-items: center;
    gap: 12px;
    border-bottom: 1px solid var(--border-color);
  }

  .sidebar-header h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 700;
    color: var(--text-primary);
    letter-spacing: -0.5px;
  }

  .nav-section {
    padding: 8px;
    flex: 1;
  }

  .section-title {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--text-muted);
    margin: 12px 8px 8px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 10px 12px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 14px;
    cursor: pointer;
    border-radius: 8px;
    transition: all 0.15s ease;
  }

  .nav-item:hover {
    background: var(--hover-bg);
    color: var(--text-primary);
  }

  .nav-item.active {
    background: var(--accent-color);
    color: white;
  }

  .nav-item .icon {
    font-size: 16px;
    width: 20px;
    text-align: center;
  }

  .badge {
    margin-left: auto;
    background: rgba(255,255,255,0.15);
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 11px;
  }

  .devices-section {
    padding: 8px;
    border-top: 1px solid var(--border-color);
  }

  .device-status {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    font-size: 13px;
    color: var(--text-muted);
  }

  .device-status.connected .dot {
    background: #4ade80;
    box-shadow: 0 0 8px rgba(74, 222, 128, 0.4);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #ef4444;
    transition: all 0.3s ease;
  }

  .sidebar-footer {
    padding: 8px;
    border-top: 1px solid var(--border-color);
  }

  .footer-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 8px 12px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 13px;
    cursor: pointer;
    border-radius: 6px;
    transition: all 0.15s;
  }

  .footer-btn:hover {
    background: var(--hover-bg);
    color: var(--text-secondary);
  }
</style>
