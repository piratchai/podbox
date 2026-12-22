<script>
  // Music Shop component — browse, purchase, and sync tracks to connected iPod
  // Replaces the original shopButton_Click functionality
  
  // Runes mode: mutated state must be $state(...) or the UI never re-renders.
  let catalog = $state([]);
  let loading = $state(false);
  let error = $state(null);
  
  async function loadCatalog() {
    loading = true;
    error = null;
    try {
      // In production: tauri.invoke('get_shop_catalog', { token })
      catalog = [
        { id: 't1', title: 'Midnight Drive', artist: 'Synthwave Collective', album: 'Neon Lights', duration: '4:05', price: '$0.99' },
        { id: 't2', title: 'Summer Breeze', artist: 'Chill Vibes', album: 'Relaxation Station', duration: '3:32', price: '$0.79' },
        { id: 't3', title: 'Electric Dreams', artist: 'Retro Future', album: 'Digital Age', duration: '5:18', price: '$1.29' },
        { id: 't4', title: 'Ocean Waves', artist: 'Nature Sounds', album: 'Peaceful Planet', duration: '6:42', price: '$0.99' },
        { id: 't5', title: 'City Lights', artist: 'Urban Echo', album: 'Metro Nights', duration: '3:55', price: '$0.99' },
        { id: 't6', title: 'Starlight', artist: 'Cosmic Drift', album: 'Galaxy Explorer', duration: '4:28', price: '$1.49' },
      ];
    } catch (e) {
      error = e.message;
    } finally {
      loading = false;
    }
  }
  
  function handlePurchase(trackId) {
    alert(`Purchase flow for track: ${trackId}`);
  }
</script>

<div class="shop">
  <div class="shop-header">
    <h1>🛍️ Music Shop</h1>
    <button class="btn btn-primary" on:click={loadCatalog}>Refresh Catalog</button>
  </div>

  {#if loading}
    <div class="loading">Loading tracks...</div>
  {:else if error}
    <div class="error-banner">Error: {error}</div>
  {:else}
    <div class="catalog-grid">
      {#each catalog as track}
        <div class="track-card">
          <div class="track-cover">
            <span class="cover-emoji">{getEmojiForGenre(track)}</span>
          </div>
          <div class="track-info">
            <h4>{track.title}</h4>
            <p class="artist">{track.artist}</p>
            <p class="album">{track.album}</p>
          </div>
          <div class="track-meta">
            <span class="duration">{track.duration}</span>
            <span class="price">{track.price}</span>
          </div>
          <button class="btn btn-primary full-width" on:click={() => handlePurchase(track.id)}>
            🛒 Purchase & Sync
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .shop { max-width: 960px; margin: 0 auto; }
  
  .shop-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 24px;
  }
  
  .shop-header h1 { font-size: 24px; margin: 0; }
  
  .catalog-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 16px;
  }
  
  .track-card {
    background: var(--card-bg);
    border-radius: 12px;
    overflow: hidden;
    transition: transform 0.15s ease;
  }
  
  .track-card:hover { transform: translateY(-3px); }
  
  .track-cover {
    height: 120px;
    background: linear-gradient(135deg, #6366f1, #8b5cf6);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 48px;
  }
  
  .track-info { padding: 12px 16px; }
  .track-info h4 { margin: 0 0 4px; font-size: 15px; }
  .artist { margin: 0; color: var(--text-muted); font-size: 13px; }
  .album { margin: 0; font-size: 12px; color: var(--text-muted); opacity: 0.7; }
  
  .track-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 16px 12px;
    font-size: 13px;
  }
  
  .price {
    font-weight: 600;
    color: #4ade80;
  }
  
  .full-width {
    width: calc(100% - 32px);
    margin: 0 16px 16px;
  }
  
  .loading, .error-banner {
    text-align: center;
    padding: 40px;
    color: var(--text-muted);
  }
  
  .error-banner { color: #ef4444; }
</style>
