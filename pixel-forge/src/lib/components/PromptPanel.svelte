<script>
  import { getTodayEventContext } from '$lib/stores/dailyEvents.js';
  import { invoke } from '@tauri-apps/api/core';
  import { projectStore } from '$lib/stores/project.svelte.js';

  let sceneInput = $derived(getTodayEventContext());
  let generating = $state(false);
  let error = $state('');
  let generated = $state(null);

  async function generate() {
    if (!sceneInput.trim()) return;
    generating = true;
    error = '';
    try {
      const result = await invoke('generate_prompts', {
        model: projectStore.opencodeModel,
        eventContext: sceneInput,
        issueNumber: String(projectStore.issueNumber),
        userRequest: projectStore.userRequest || '',
      });
      generated = result;
    } catch (e) {
      error = String(e);
    } finally {
      generating = false;
    }
  }

  async function generateFromTemplate() {
    generating = true;
    error = '';
    try {
      const result = await invoke('generate_prompts_template', {
        eventContext: sceneInput,
        issueNumber: String(projectStore.issueNumber),
      });
      generated = result;
    } catch (e) {
      error = String(e);
    } finally {
      generating = false;
    }
  }
</script>

<div class="prompt-panel">
  <div class="section">
    <label class="label">场景描述</label>
    <textarea bind:value={sceneInput} placeholder="输入场景描述..." rows="4"></textarea>
  </div>

  <div class="btn-row">
    <button class="btn-primary" onclick={generate} disabled={generating}>
      {generating ? '生成中...' : '两步生成'}
    </button>
    <button class="btn accent" onclick={generateFromTemplate} disabled={generating}>
      模板生成
    </button>
  </div>

  {#if error}
    <div class="error">{error}</div>
  {/if}

  {#if generated}
    <div class="layers">
      <div class="layer-card">
        <div class="layer-header">背景</div>
        <div class="layer-prompt">{generated.background}</div>
      </div>
      <div class="layer-card">
        <div class="layer-header">noosdaily文字</div>
        <div class="layer-prompt">{generated.text}</div>
      </div>
      <div class="layer-card">
        <div class="layer-header">元素</div>
        <div class="layer-prompt">{generated.element}</div>
      </div>
      <div class="layer-card">
        <div class="layer-header">特效</div>
        <div class="layer-prompt">{generated.effect}</div>
      </div>
    </div>
  {/if}
</div>

<style>
  .prompt-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px;
  }
  .label {
    font-size: 13px;
    font-weight: 600;
    margin-bottom: 4px;
    color: var(--text-secondary);
  }
  textarea {
    width: 100%;
    resize: vertical;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 8px;
    font-size: 13px;
    color: var(--text);
  }
  .btn-row {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .btn-primary {
    padding: 10px 16px;
    background: var(--accent);
    color: white;
    border: none;
    border-radius: 6px;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    transition: opacity 0.2s;
  }
  .btn-primary:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .btn-primary:hover:not(:disabled) {
    opacity: 0.9;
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
  .btn:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--border-hover);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .btn.accent {
    background: var(--accent-bg);
    border-color: var(--accent-border);
    color: var(--accent);
  }
  .btn.accent:hover:not(:disabled) {
    background: rgba(232, 184, 48, 0.2);
  }
  .error {
    background: #3a1a1a;
    color: #ff6b6b;
    padding: 8px 12px;
    border-radius: 6px;
    font-size: 12px;
  }
  .layers {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .layer-card {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 10px;
  }
  .layer-header {
    font-size: 12px;
    font-weight: 700;
    color: var(--accent);
    margin-bottom: 6px;
    text-transform: uppercase;
  }
  .layer-prompt {
    font-size: 12px;
    color: var(--text-secondary);
    line-height: 1.5;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>