<script>
  import PromptPanel from '$lib/components/PromptPanel.svelte';
  import AssetPanel from '$lib/components/AssetPanel.svelte';
  import ComposePanel from '$lib/components/ComposePanel.svelte';
  import { projectStore } from '$lib/stores/project.svelte.js';
  import { getTodayEventName } from '$lib/stores/dailyEvents.js';
  import { invoke } from '@tauri-apps/api/core';

  let showSettings = $state(false);
  let saveMsg = $state('');

  const SOLAR_TERMS = [
    '立春','雨水','惊蛰','春分','清明','谷雨',
    '立夏','小满','芒种','夏至','小暑','大暑',
    '立秋','处暑','白露','秋分','寒露','霜降',
    '立冬','小雪','大雪','冬至','小寒','大寒',
  ];

  async function saveProject() {
    try {
      await invoke('save_project', {
        state: {
          name: projectStore.name,
          output_width: projectStore.outputWidth,
          output_height: projectStore.outputHeight,
          total_frames: projectStore.totalFrames,
          frame_duration_ms: projectStore.frameDuration,
          output_format: projectStore.outputFormat,
          solar_term: projectStore.solarTerm,
          issue_number: projectStore.issueNumber,
          opencode_model: projectStore.opencodeModel,
        },
      });
      saveMsg = '已保存';
      setTimeout(() => saveMsg = '', 2000);
    } catch (e) {
      saveMsg = `保存失败: ${e}`;
    }
  }

  async function loadProject() {
    try {
      const state = await invoke('load_project');
      projectStore.name = state.name;
      projectStore.outputWidth = state.output_width;
      projectStore.outputHeight = state.output_height;
      projectStore.totalFrames = state.total_frames;
      projectStore.frameDuration = state.frame_duration_ms;
      projectStore.outputFormat = state.output_format;
      projectStore.solarTerm = state.solar_term;
      projectStore.issueNumber = state.issue_number;
      projectStore.opencodeModel = state.opencode_model;
      saveMsg = '已加载';
      setTimeout(() => saveMsg = '', 2000);
    } catch {
      saveMsg = '无已保存项目';
      setTimeout(() => saveMsg = '', 2000);
    }
  }
</script>

<div class="app-layout">
  <!-- 顶部栏 -->
  <header class="app-header">
    <div class="header-left">
      <h1 class="logo">PixelForge</h1>
      <span class="subtitle">像素动图生成器</span>
    </div>
    <div class="header-center">
      <input class="project-name" bind:value={projectStore.name} />
      <span class="divider">·</span>
      <label class="header-field">
        <span class="field-label">节气</span>
        <select bind:value={projectStore.solarTerm} class="field-select">
          {#each SOLAR_TERMS as term}
            <option value={term}>{term}</option>
          {/each}
        </select>
      </label>
      <label class="header-field">
        <span class="field-label">期号</span>
        <input type="number" class="field-input" bind:value={projectStore.issueNumber} min="1" />
      </label>
      <label class="header-field">
        <span class="field-label">尺寸</span>
        <span class="field-value">{projectStore.outputWidth}×{projectStore.outputHeight}</span>
      </label>
      <label class="header-field">
        <span class="field-label">帧数</span>
        <input type="number" class="field-input sm" bind:value={projectStore.totalFrames} min="1" max="120" />
      </label>
    </div>
    <div class="header-right">
      <span class="today-event">{getTodayEventName() || ''}</span>
      <button class="btn icon" onclick={() => showSettings = !showSettings} title="设置">⚙</button>
      <button class="btn" onclick={saveProject}>💾 保存</button>
      <button class="btn" onclick={loadProject}>📂 加载</button>
      {#if saveMsg}
        <span class="save-msg">{saveMsg}</span>
      {/if}
    </div>
  </header>

  <!-- 设置面板 -->
  {#if showSettings}
    <div class="settings-bar">
      <label class="setting-item">
        <span>宽度</span>
        <input type="number" bind:value={projectStore.outputWidth} min="1" max="4096" />
      </label>
      <label class="setting-item">
        <span>高度</span>
        <input type="number" bind:value={projectStore.outputHeight} min="1" max="4096" />
      </label>
      <label class="setting-item">
        <span>帧数</span>
        <input type="number" bind:value={projectStore.totalFrames} min="1" max="120" />
      </label>
      <label class="setting-item">
        <span>帧间隔(ms)</span>
        <input type="number" bind:value={projectStore.frameDuration} min="16" max="5000" />
      </label>
      <label class="setting-item">
        <span>格式</span>
        <select bind:value={projectStore.outputFormat}>
          <option value="GIF">GIF</option>
          <option value="APNG">APNG</option>
        </select>
      </label>
      <label class="setting-item">
        <span>模型</span>
        <select bind:value={projectStore.opencodeModel}>
          <option value="opencode/deepseek-v4-flash-free">DeepSeek V4 Flash (免费)</option>
          <option value="opencode/deepseek-v4">DeepSeek V4</option>
          <option value="opencode/gpt-4.1">GPT-4.1</option>
          <option value="opencode/claude-sonnet-4">Claude Sonnet 4</option>
        </select>
      </label>
    </div>
  {/if}

  <!-- 主面板 -->
  <main class="panels">
    <section class="panel panel-prompt">
      <h2 class="panel-title">提示词</h2>
      <div class="panel-body">
        <PromptPanel />
      </div>
    </section>

    <section class="panel panel-assets">
      <h2 class="panel-title">素材</h2>
      <div class="panel-body">
        <AssetPanel />
      </div>
    </section>

    <section class="panel panel-compose">
      <h2 class="panel-title">合成</h2>
      <div class="panel-body">
        <ComposePanel />
      </div>
    </section>
  </main>
</div>

<style>
  .app-layout {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .app-header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 16px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-default);
    flex-shrink: 0;
  }
  .header-left {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .logo {
    font-size: 18px;
    font-weight: 700;
    color: var(--accent);
    margin: 0;
  }
  .subtitle {
    font-size: 12px;
    color: var(--text-dim);
  }
  .header-center {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
  }
  .project-name {
    background: transparent;
    border: 1px solid transparent;
    border-radius: 4px;
    padding: 2px 6px;
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    max-width: 160px;
  }
  .project-name:hover,
  .project-name:focus {
    border-color: var(--border);
    background: var(--bg-secondary);
  }
  .divider {
    color: var(--text-dim);
  }
  .header-field {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
  }
  .field-label {
    color: var(--text-tertiary);
  }
  .field-value {
    color: var(--text-secondary);
    font-family: monospace;
    font-size: 12px;
  }
  .field-select {
    padding: 2px 4px;
    font-size: 12px;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text);
  }
  .field-input {
    width: 50px;
    padding: 2px 4px;
    font-size: 12px;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text);
    text-align: center;
  }
  .field-input.sm {
    width: 40px;
  }
  .header-right {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .today-event {
    font-size: 11px;
    color: var(--accent);
    font-weight: 600;
    padding: 2px 8px;
    background: var(--accent-bg);
    border-radius: 10px;
  }
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 4px 10px;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
  }
  .btn:hover {
    background: var(--bg-hover);
    border-color: var(--border-hover);
  }
  .btn.icon {
    width: 28px;
    height: 28px;
    padding: 0;
    font-size: 16px;
  }
  .save-msg {
    font-size: 11px;
    color: var(--accent);
  }

  .settings-bar {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 6px 16px;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-default);
    flex-shrink: 0;
    flex-wrap: wrap;
  }
  .setting-item {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
    color: var(--text-secondary);
  }
  .setting-item input,
  .setting-item select {
    padding: 2px 6px;
    font-size: 12px;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text);
    width: auto;
  }

  .panels {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .panel {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    border-right: 1px solid var(--border-default);
  }
  .panel:last-child {
    border-right: none;
  }

  .panel-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 8px 12px;
    margin: 0;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-default);
    flex-shrink: 0;
  }
  .panel-body {
    flex: 1;
    overflow-y: auto;
  }
</style>