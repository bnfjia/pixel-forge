<script>
  import { open } from '@tauri-apps/plugin-dialog';
  import { invoke } from '@tauri-apps/api/core';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { assetStore } from '$lib/stores/assets.svelte.js';
  import { projectStore } from '$lib/stores/project.svelte.js';

  let importError = $state('');

  // 三个模块 Tab
  let activeModule = $state('background'); // background | text | element

  const MODULES = [
    { key: 'background', label: '背景', icon: '🌄' },
    { key: 'text', label: 'noosdaily', icon: '✏️' },
    { key: 'element', label: '元素/特效', icon: '✨' },
  ];

  // 获取当前模块的图层
  function getModuleLayers() {
    return projectStore.layers.filter(l => l.module === activeModule);
  }

  // 导入图片
  async function importImage() {
    importError = '';
    try {
      const selected = await open({
        multiple: true,
        filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp'] }],
      });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      for (const filePath of paths) {
        const name = filePath.split(/[\\/]/).pop();
        const assetId = crypto.randomUUID();
        assetStore.addAsset({
          id: assetId,
          name,
          path: filePath,
          width: 0,
          height: 0,
          frames: 1,
          module: activeModule,
        });
        // 自动添加为图层
        projectStore.addLayer({
          id: crypto.randomUUID(),
          assetId,
          name,
          path: filePath,
          module: activeModule,
          visible: true,
          opacity: 1,
          offsetX: 0,
          offsetY: 0,
          frames: 1,
        });
      }
    } catch (e) {
      importError = String(e);
    }
  }

  // 导入精灵表
  async function importSpriteSheet() {
    importError = '';
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp'] }],
      });
      if (!selected) return;
      const name = selected.split(/[\\/]/).pop();
      const assetId = crypto.randomUUID();
      assetStore.addAsset({
        id: assetId,
        name,
        path: selected,
        width: 0,
        height: 0,
        frames: 1,
        module: activeModule,
      });
      projectStore.addLayer({
        id: crypto.randomUUID(),
        assetId,
        name,
        path: selected,
        module: activeModule,
        visible: true,
        opacity: 1,
        offsetX: 0,
        offsetY: 0,
        frames: 1,
      });
    } catch (e) {
      importError = String(e);
    }
  }

  function removeAsset(id) {
    assetStore.removeAsset(id);
  }

  function toggleLayerVisibility(layerId) {
    const layer = projectStore.layers.find(l => l.id === layerId);
    if (layer) projectStore.updateLayer(layerId, { visible: !layer.visible });
  }

  function removeLayer(layerId) {
    projectStore.removeLayer(layerId);
  }
</script>

<div class="asset-panel">
  <!-- 模块 Tab -->
  <div class="module-tabs">
    {#each MODULES as mod (mod.key)}
      <button
        class="module-tab"
        class:active={activeModule === mod.key}
        onclick={() => activeModule = mod.key}
      >
        <span class="tab-icon">{mod.icon}</span>
        <span class="tab-label">{mod.label}</span>
      </button>
    {/each}
  </div>

  <!-- 操作栏 -->
  <div class="panel-toolbar">
    <button class="btn icon" onclick={importImage} title="导入图片">+ 图片</button>
    <button class="btn icon" onclick={importSpriteSheet} title="导入精灵表">+ 精灵表</button>
  </div>

  {#if importError}
    <div class="error">{importError}</div>
  {/if}

  <!-- 当前模块的素材库 -->
  <div class="asset-section">
    <div class="section-title">素材库 · {MODULES.find(m => m.key === activeModule)?.label}</div>
    <div class="asset-list">
      {#each Object.values(assetStore.assets).filter(a => a.module === activeModule) as asset (asset.id)}
        <div class="asset-item">
          <div class="asset-preview">
            <img src={asset.path ? convertFileSrc(asset.path) : ''} alt={asset.name} />
          </div>
          <div class="asset-info">
            <span class="asset-name">{asset.name}</span>
            <span class="asset-meta">{asset.width}×{asset.height} · {asset.frames}帧</span>
          </div>
          <button class="btn sm danger" onclick={() => removeAsset(asset.id)} title="删除">×</button>
        </div>
      {/each}
      {#if Object.values(assetStore.assets).filter(a => a.module === activeModule).length === 0}
        <div class="empty">暂无素材，点击上方导入</div>
      {/if}
    </div>
  </div>

  <!-- 当前模块的图层列表 -->
  <div class="layer-section">
    <div class="section-title">图层 · {MODULES.find(m => m.key === activeModule)?.label}</div>
    <div class="layer-list">
      {#each getModuleLayers() as layer (layer.id)}
        <div class="layer-row">
          <button class="btn icon sm" onclick={() => toggleLayerVisibility(layer.id)} title="显示/隐藏">
            {layer.visible ? '👁' : '—'}
          </button>
          <span class="layer-name">{layer.name}</span>
          <button class="btn icon sm" onclick={() => projectStore.moveLayerUp(layer.id)} title="上移">↑</button>
          <button class="btn icon sm" onclick={() => projectStore.moveLayerDown(layer.id)} title="下移">↓</button>
          <button class="btn icon sm danger" onclick={() => removeLayer(layer.id)} title="删除">×</button>
        </div>
      {/each}
      {#if getModuleLayers().length === 0}
        <div class="empty">暂无图层</div>
      {/if}
    </div>
  </div>
</div>

<style>
  .asset-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .module-tabs {
    display: flex;
    border-bottom: 1px solid var(--border);
    background: var(--bg-surface);
  }
  .module-tab {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 8px 4px;
    background: transparent;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--text-secondary);
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
  }
  .module-tab:hover {
    background: var(--bg-hover);
  }
  .module-tab.active {
    color: var(--accent);
    border-bottom-color: var(--accent);
    font-weight: 600;
  }
  .tab-icon {
    font-size: 14px;
  }
  .tab-label {
    font-size: 11px;
  }

  .panel-toolbar {
    display: flex;
    gap: 4px;
    padding: 8px 10px;
    border-bottom: 1px solid var(--border);
  }

  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 6px 14px;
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
  .btn.icon {
    padding: 6px 10px;
  }
  .btn.sm {
    width: 24px;
    height: 24px;
    padding: 0;
    font-size: 14px;
  }
  .btn.danger:hover {
    background: #3a1a1a;
    border-color: #ff6b6b;
    color: #ff6b6b;
  }

  .error {
    background: #3a1a1a;
    color: #ff6b6b;
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 12px;
    margin: 8px;
  }

  .section-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-tertiary);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 8px 10px 4px;
  }

  .asset-section {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    border-bottom: 1px solid var(--border);
  }
  .asset-list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 8px;
  }
  .asset-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    margin-bottom: 4px;
    background: var(--bg-surface);
  }
  .asset-preview {
    width: 36px;
    height: 36px;
    border-radius: 4px;
    overflow: hidden;
    background: var(--bg-secondary);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .asset-preview img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    image-rendering: pixelated;
  }
  .asset-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .asset-name {
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .asset-meta {
    font-size: 11px;
    color: var(--text-tertiary);
  }

  .layer-section {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .layer-list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 8px;
  }
  .layer-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: 4px;
    transition: background 0.15s;
  }
  .layer-row:hover {
    background: var(--bg-hover);
  }
  .layer-name {
    flex: 1;
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .empty {
    text-align: center;
    color: var(--text-tertiary);
    font-size: 12px;
    padding: 16px;
  }
</style>