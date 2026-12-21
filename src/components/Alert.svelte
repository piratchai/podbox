<script>
  // Toast notification component — replaces frmAlert from original app
  export let message = '';
  export let type = 'info'; // 'success' | 'warning' | 'error' | 'info'
  export let visible = false;
  
  $: icon = { success: '✅', warning: '⚠️', error: '❌', info: 'ℹ️' }[type];
  $: cls = `alert alert-{type}`;
</script>

{#if visible}
  <div class={cls} on:click={() => visible = false}>
    <span class="icon">{icon}</span>
    <span class="message">{message}</span>
    <button class="dismiss">×</button>
  </div>
{/if}

<style>
  .alert {
    position: fixed;
    top: 20px;
    right: 20px;
    background: var(--card-bg);
    border-radius: 10px;
    padding: 12px 20px;
    display: flex;
    align-items: center;
    gap: 10px;
    box-shadow: 0 4px 20px rgba(0,0,0,0.3);
    z-index: 9999;
    cursor: pointer;
    animation: slideIn 0.3s ease;
    max-width: 320px;
    font-size: 14px;
  }
  
  .alert-success { border-left: 4px solid #4ade80; }
  .alert-warning { border-left: 4px solid #f59e0b; }
  .alert-error   { border-left: 4px solid #ef4444; }
  .alert-info    { border-left: 4px solid #6366f1; }
  
  .dismiss {
    margin-left: auto;
    background: none;
    border: none;
    color: var(--text-muted);
    font-size: 18px;
    cursor: pointer;
  }
  
  @keyframes slideIn {
    from { transform: translateX(100%); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
  }
</style>
