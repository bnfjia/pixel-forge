<script>
  import { projectStore } from '$lib/stores/project.svelte.js';
  import { assetStore } from '$lib/stores/assets.svelte.js';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { invoke } from '@tauri-apps/api/core';

  let currentFrame = $state(0);
  let playing = $state(false);
  let playTimer = $state(null);
  let zoom = $state(2);
  let draggingLayerId = $state(null);
  let dragStartX = $state(0);
  let dragStartY = $state(0);
  let dragStartOffsetX = $state(0);
  let dragStartOffsetY = $state(0);
  let exportError = $state('');
  let exporting = $state(false);
  let exportSuccess = $state('');

  // Rebuild play interval when frameDuration changes
  $effect(() => {
    const dur = projectStore.frameDuration;
    if (playing) {
      clearInterval(playTimer);
      playTimer = setInterval(() => {
        currentFrame = (currentFrame + 1) % projectStore.totalFrames;
      }, dur);
    }
  });

  function togglePlay() {
    if (playing) {
      clearInterval(playTimer);
      playTimer = null;
      playing = false;
    } else {
      playing = true;
      playTimer = setInterval(() => {
        currentFrame = (currentFrame + 1) % projectStore.totalFrames;
      }, projectStore.frameDuration);
    }
  }

  function startDrag(e, layer) {
    draggingLayerId = layer.id;
    dragStartX = e.clientX;
    dragStartY = e.clientY;
    dragStartOffsetX = layer.offsetX;
    dragStartOffsetY = layer.offsetY;
    e.target.setPointerCapture(e.pointerId);
  }

  function onDragMove(e) {
    if (!draggingLayerId) return;
    const scale = zoom;
    const dx = (e.clientX - dragStartX) / scale;
    const dy = (e.clientY - dragStartY) / scale;
    projectStore.updateLayer(draggingLayerId, {
      offsetX: Math.round(dragStartOffsetX + dx),
      offsetY: Math.round(dragStartOffsetY + dy),
    });
  }

  function endDrag(e) {
    if (draggingLayerId && e.target.hasPointerCapture(e.pointerId)) {
      e.target.releasePointerCapture(e.pointerId);
    }
    draggingLayerId = null;
  }

  function toggleLayerVisibility(layerId) {
    const layer = projectStore.layers.find(l => l.id === layerId);
    if (!layer) return;
    projectStore.updateLayer(layerId, { visible: !layer.visible });
  }

  function zoomIn() { zoom = Math.min(zoom + 1, 8); }
  function zoomOut() { zoom = Math.max(zoom - 1, 1); }
  function zoomReset() { zoom = 2; }

  function setSpeed(ms) {
    projectStore.frameDuration = ms;
  }

  async function exportAnimation() {
    exportError = '';
    exportSuccess = '';
    exporting = true;
    try {
      const selected = await open({
        multiple: false,
        directory: true,
        title: '选择导出目录',
      });
      if (!selected) { exporting = false; return; }

      const outputDir = selected;
      const layers = projectStore.layers.map(l => ({
        asset_path: l.path,
        sprite_paths: [],
        visible: l.visiblePerFrame || Array(projectStore.totalFrames).fill(l.visible),
        offset_x: l.offsetX || 0,
        offset_y: l.offsetY || 0,
        opacity: l.opacityPerFrame || Array(projectStore.totalFrames).fill(l.opacity || 1),
        anchor: 'Center',
        frames: l.frames || 1,
        asset_type: l.module === 'background' ? 'Background' : l.module === 'text' ? 'Text' : 'Element',
        blend_mode: 'Normal',
      }));

      const ext = projectStore.outputFormat === 'APNG' ? 'png' : 'gif';
      const filename = `${projectStore.name}_${projectStore.solarTerm}_${projectStore.issueNumber}.${ext}`;
      const outputPath = `${outputDir}/${filename}`;

      await invoke('export_animation', {
        req: {
          output_path: outputPath,
          output_width: projectStore.outputWidth,
          output_height: projectStore.outputHeight,
          total_frames: projectStore.totalFrames,
          frame_duration_ms: projectStore.frameDuration,
          output_format: projectStore.outputFormat,
          layers,
        },
      });
      exportSuccess = `导出成功: ${outputPath}`;
    } catch (e) {
      exportError = String(e);
    } finally {
      exporting = false;
    }
  }

  // Clean up on unmount
  $effect(() => {
    return () => {
      if (playTimer) clearInterval(playTimer);
    };
  });
</script>

<div class="compose-panel">
  <!-- 工具栏 -->
  <div class="toolbar">
    <div class="toolbar-group">
      <button class="btn icon" onclick={togglePlay} title="{playing ? '暂停' : '播放'}">
        {playing ? '⏸' : '▶'}
      </button>
      <input
        type="range"
        min="0"
        max={projectStore.totalFrames - 1}
        bind:value={currentFrame}
        disabled={playing}
      />
      <span class="frame-label">{currentFrame + 1}/{projectStore.totalFrames}</span>
    </div>
    <div class="toolbar-group">
      <button class="btn icon" onclick={zoomOut} title="缩小">−</button>
      <span class="zoom-label">{zoom}x</span>
      <button class="btn icon" onclick={zoomIn} title="放大">+</button>
      <button class="btn icon" onclick={zoomReset} title="重置">1:1</button>
    </div>
    <div class="toolbar-group">
      <label class="speed-label">调速</label>
      <button class="btn sm" class:active={projectStore.frameDuration === 50} onclick={() => setSpeed(50)}>50ms</button>
      <button class="btn sm" class:active={projectStore.frameDuration === 100} onclick={() => setSpeed(100)}>100ms</button>
      <button class="btn sm" class:active={projectStore.frameDuration === 150} onclick={() => setSpeed(150)}>150ms</button>
      <button class="btn sm" class:active={projectStore.frameDuration === 200} onclick={() => setSpeed(200)}>200ms</button>
    </div>
    <div class="toolbar-group">
      <select bind:value={projectStore.outputFormat} class="format-select">
        <option value="GIF">GIF</option>
        <option value="APNG">APNG</option>
      </select>
      <button class="btn export" onclick={exportAnimation} disabled={exporting}>
        {exporting ? '导出中...' : '📥 导出'}
      </button>
    </div>
  </div>

  <!-- Canvas Preview -->
  <div class="canvas-area">
    <div
      class="preview-frame"
      style="width: {projectStore.outputWidth * zoom}px; height: {projectStore.outputHeight * zoom}px;"
    >
      {#each projectStore.layers as layer (layer.id)}
        {#if layer.visible && (layer.visiblePerFrame?.[currentFrame] ?? true)}
          <img
            class="layer-img"
            src={layer.path ? convertFileSrc(layer.path) : ''}
            alt={layer.name}
            style="
              width: {projectStore.outputWidth * zoom}px;
              height: {projectStore.outputHeight * zoom}px;
              left: {(layer.offsetX || 0) * zoom}px;
              top: {(layer.offsetY || 0) * zoom}px;
              opacity: {layer.opacityPerFrame?.[currentFrame] ?? layer.opacity ?? 1};
              cursor: {draggingLayerId === layer.id ? 'grabbing' : 'grab'};
            "
            onpointerdown={(e) => startDrag(e, layer)}
            onpointermove={onDragMove}
            onpointerup={endDrag}
          />
        {/if}
      {/each}
    </div>
  </div>

  {#if exportError}
    <div class="error">{exportError}</div>
  {/if}
  {#if exportSuccess}
    <div class="success">{exportSuccess}</div>
  {/if}

  <!-- Layer List (all modules) -->
  <div class="layer-list">
    <div class="layer-list-header">
      <span>全部图层</span>
      <span class="meta">{projectStore.layers.length} 层</span>
    </div>
    {#each [...projectStore.layers].reverse() as layer (layer.id)}
      <div class="layer-row" class:dragging={draggingLayerId === layer.id}>
        <button class="btn icon sm" onclick={() => toggleLayerVisibility(layer.id)}>
          {layer.visible ? '👁' : '—'}
        </button>
        <span class="layer-module">{layer.module === 'background' ? '🌄' : layer.module === 'text' ? '✏️' : '✨'}</span>
        <span class="layer-name">{layer.name}</span>
        <span class="layer-offset">({layer.offsetX},{layer.offsetY})</span>
        <button class="btn icon sm" onclick={() => projectStore.moveLayerUp(layer.id)} title="上移">↑</button>
        <button class="btn icon sm" onclick={() => projectStore.moveLayerDown(layer.id)} title="下移">↓</button>
        <button class="btn icon sm danger" onclick={() => projectStore.removeLayer(layer.id)} title="删除">×</button>
      </div>
    {/each}
    {#if projectStore.layers.length === 0}
      <div class="empty">从素材面板添加图层</div>
    {/if}
  </div>
</div>

<style>
  .compose-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 12px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
    flex-shrink: 0;
  }
  .toolbar-group {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .toolbar-group + .toolbar-group {
    padding-left: 8px;
    border-left: 1px solid var(--border);
  }

  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 5px 10px;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
    white-space: nowrap;
  }
  .btn:hover {
    background: var(--bg-hover);
    border-color: var(--border-hover);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .btn.icon {
    width: 28px;
    height: 28px;
    padding: 0;
    font-size: 15px;
  }
  .btn.sm {
    padding: 3px 8px;
    font-size: 11px;
  }
  .btn.sm.active {
    background: var(--accent-bg);
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
  }
  .btn.danger:hover {
    background: #3a1a1a;
    border-color: #ff6b6b;
    color: #ff6b6b;
  }
  .btn.export {
    background: var(--accent);
    color: #000;
    border-color: var(--accent);
    font-weight: 600;
  }
  .btn.export:hover:not(:disabled) {
    opacity: 0.9;
  }

  .frame-label {
    font-size: 12px;
    color: var(--text-tertiary);
    min-width: 40px;
    text-align: center;
  }
  .zoom-label {
    font-size: 12px;
    color: var(--text-secondary);
    min-width: 30px;
    text-align: center;
  }
  .speed-label {
    font-size: 11px;
    color: var(--text-tertiary);
    margin-right: 2px;
  }

  .format-select {
    padding: 3px 6px;
    font-size: 12px;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: 4px;
    color: var(--text-primary);
    cursor: pointer;
  }

  .canvas-area {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border);
    min-height: 0;
    overflow: auto;
  }
  .preview-frame {
    position: relative;
    background: repeating-conic-gradient(#222 0% 25%, #333 0% 50%) 50% / 16px 16px;
    border: 2px solid var(--border);
    border-radius: 4px;
    overflow: hidden;
    image-rendering: pixelated;
    flex-shrink: 0;
  }
  .layer-img {
    position: absolute;
    image-rendering: pixelated;
    user-select: none;
  }

  .error {
    background: #3a1a1a;
    color: #ff6b6b;
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 12px;
    margin: 4px 8px;
  }
  .success {
    background: #1a3a1a;
    color: #6bffb8;
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 12px;
    margin: 4px 8px;
  }

  .layer-list {
    flex: 0 0 auto;
    max-height: 200px;
    overflow-y: auto;
    padding: 4px 8px;
  }
  .layer-list-header {
    display: flex;
    justify-content: space-between;
    padding: 4px 8px;
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  .layer-list-header .meta {
    font-weight: 400;
    font-size: 11px;
    color: var(--text-tertiary);
  }
  .layer-row {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 8px;
    border-radius: 4px;
    transition: background 0.15s;
  }
  .layer-row:hover {
    background: var(--bg-hover);
  }
  .layer-row.dragging {
    background: var(--bg-hover);
    border: 1px solid var(--accent);
  }
  .layer-module {
    font-size: 12px;
  }
  .layer-name {
    flex: 1;
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .layer-offset {
    font-size: 10px;
    color: var(--text-tertiary);
    font-family: monospace;
  }
  .btn.icon.sm {
    width: 22px;
    height: 22px;
    padding: 0;
    font-size: 12px;
  }
  .empty {
    text-align: center;
    color: var(--text-tertiary);
    font-size: 12px;
    padding: 16px;
  }
</style>