<script>
  // Usage / Stats component — shows storage breakdown, music statistics
  // Replaces the original usageButton_Click functionality
  
  let stats = {
    total_tracks: 247,
    total_artists: 89,
    total_albums: 56,
    total_duration_hours: 12.4,
    genres: [
      { name: 'Electronic', count: 62, color: '#6366f1' },
      { name: 'Rock', count: 48, color: '#ef4444' },
      { name: 'Jazz', count: 31, color: '#f59e0b' },
      { name: 'Classical', count: 24, color: '#10b981' },
      { name: 'Pop', count: 38, color: '#ec4899' },
      { name: 'Hip-Hop', count: 44, color: '#8b5cf6' },
    ],
    artists_top: [
      { name: 'Daft Punk', tracks: 18 },
      { name: 'Radiohead', tracks: 15 },
      { name: 'Miles Davis', tracks: 12 },
      { name: 'Beyoncé', tracks: 14 },
      { name: 'Led Zeppelin', tracks: 11 },
    ],
  };
  
  function formatHours(h) {
    const hours = Math.floor(h);
    const mins = Math.round((h - hours) * 60);
    return `${hours}h ${mins}m`;
  }
</script>

<div class="usage">
  <div class="header-row">
    <h1>📊 Usage Statistics</h1>
  </div>

  <!-- Summary Cards -->
  <div class="summary-cards">
    <div class="stat-card">
      <span class="stat-icon">🎵</span>
      <span class="stat-value">{stats.total_tracks}</span>
      <span class="stat-label">Total Tracks</span>
    </div>
    <div class="stat-card">
      <span class="stat-icon">👤</span>
      <span class="stat-value">{stats.total_artists}</span>
      <span class="stat-label">Artists</span>
    </div>
    <div class="stat-card">
      <span class="stat-icon">💿</span>
      <span class="stat-value">{stats.total_albums}</span>
      <span class="stat-label">Albums</span>
    </div>
    <div class="stat-card">
      <span class="stat-icon">⏱️</span>
      <span class="stat-value">{formatHours(stats.total_duration_hours)}</span>
      <span class="stat-label">Listening Time</span>
    </div>
  </div>

  <div class="two-column">
    <!-- Genre Breakdown -->
    <div class="panel">
      <h3>Genre Breakdown</h3>
      {#each stats.genres as genre}
        <div class="genre-bar">
          <span class="genre-name">{genre.name}</span>
          <div class="bar-track">
            <div class="bar-segment" style="width: {getPercent(genre.count)}%; background: {genre.color}"></div>
          </div>
          <span class="genre-count">{genre.count}</span>
        </div>
      {/each}
    </div>

    <!-- Top Artists -->
    <div class="panel">
      <h3>Top Artists</h3>
      <div class="artist-list">
        {#each stats.artists_top as artist, i}
          <div class="artist-row">
            <span class="rank #{i}">#{"01234"[i]}</span>
            <div class="artist-details">
              <span class="name">{artist.name}</span>
              <span class="track-count">{artist.tracks} tracks</span>
            </div>
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .usage { max-width: 800px; margin: 0 auto; }
  .header-row h1 { font-size: 24px; margin: 0 0 20px; }
  
  .summary-cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
    margin-bottom: 24px;
  }
  
  .stat-card {
    background: var(--card-bg);
    border-radius: 12px;
    padding: 16px;
    text-align: center;
  }
  
  .stat-icon { font-size: 24px; display: block; margin-bottom: 4px; }
  .stat-value { font-size: 22px; font-weight: 700; display: block; }
  .stat-label { font-size: 12px; color: var(--text-muted); }
  
  .two-column {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
  }
  
  .panel {
    background: var(--card-bg);
    border-radius: 12px;
    padding: 20px;
  }
  
  .panel h3 { margin: 0 0 16px; font-size: 16px; }
  
  .genre-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }
  
  .genre-name { width: 80px; font-size: 13px; }
  .genre-count { width: 30px; font-size: 13px; text-align: right; }
  
  .bar-track {
    flex: 1;
    height: 8px;
    background: var(--surface);
    border-radius: 4px;
    overflow: hidden;
  }
  
  .bar-segment {
    height: 100%;
    border-radius: 4px;
  }
  
  .artist-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
  }
  
  .rank {
    width: 24px;
    font-weight: 700;
    font-size: 16px;
    color: var(--text-muted);
  }
  
  .artist-details {
    display: flex;
    flex-direction: column;
  }
  
  .artist-details .name { font-size: 14px; }
  .artist-details .track-count { font-size: 12px; color: var(--text-muted); }
</style>
