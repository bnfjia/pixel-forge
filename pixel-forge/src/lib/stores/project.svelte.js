// Project store — manages project settings and layer composition
import { invoke } from '@tauri-apps/api/core';

const DEFAULTS = {
  outputWidth: 335,
  outputHeight: 100,
  totalFrames: 12,
  frameDuration: 100,
  opencodeModel: 'opencode/deepseek-v4-flash-free',
};

function createProjectStore() {
  let name = $state('未命名项目');
  let outputWidth = $state(DEFAULTS.outputWidth);
  let outputHeight = $state(DEFAULTS.outputHeight);
  let totalFrames = $state(DEFAULTS.totalFrames);
  let frameDuration = $state(DEFAULTS.frameDuration);
  let outputFormat = $state('GIF');
  let solarTerm = $state('立春');
  let issueNumber = $state(131);
  let userRequest = $state('');
  let opencodeModel = $state(DEFAULTS.opencodeModel);
  let designPurposes = $state([]);
  let exporting = $state(false);
  let configError = $state(null);

  // Layers — the core composition state, each layer belongs to a module
  let layers = $state([]);

  function addLayer(layer) {
    layer.visiblePerFrame = layer.visiblePerFrame || Array(totalFrames).fill(true);
    layer.opacityPerFrame = layer.opacityPerFrame || Array(totalFrames).fill(layer.opacity || 1);
    layer.module = layer.module || 'element';
    layers = [...layers, layer];
  }

  function removeLayer(layerId) {
    layers = layers.filter(l => l.id !== layerId);
  }

  function removeLayersByAssetId(assetId) {
    layers = layers.filter(l => l.assetId !== assetId);
  }

  function updateLayer(layerId, updates) {
    layers = layers.map(l => l.id === layerId ? { ...l, ...updates } : l);
  }

  function moveLayerUp(layerId) {
    const idx = layers.findIndex(l => l.id === layerId);
    if (idx < 0 || idx >= layers.length - 1) return;
    const nl = [...layers];
    [nl[idx], nl[idx + 1]] = [nl[idx + 1], nl[idx]];
    layers = nl;
  }

  function moveLayerDown(layerId) {
    const idx = layers.findIndex(l => l.id === layerId);
    if (idx <= 0) return;
    const nl = [...layers];
    [nl[idx], nl[idx - 1]] = [nl[idx - 1], nl[idx]];
    layers = nl;
  }

  function syncFrameArrays(n) {
    totalFrames = n;
    layers = layers.map(layer => {
      const visiblePerFrame = [...(layer.visiblePerFrame || Array(n).fill(true))];
      const opacityPerFrame = [...(layer.opacityPerFrame || Array(n).fill(layer.opacity || 1))];
      while (visiblePerFrame.length < n) visiblePerFrame.push(true);
      visiblePerFrame.length = n;
      while (opacityPerFrame.length < n) opacityPerFrame.push(layer.opacity || 1);
      opacityPerFrame.length = n;
      return { ...layer, visiblePerFrame, opacityPerFrame };
    });
  }

  function setTotalFrames(v) {
    const old = totalFrames;
    totalFrames = v;
    if (old !== v) syncFrameArrays(v);
  }

  async function loadConfig() {
    try {
      const config = await invoke('load_config');
      outputWidth = config.output.default_width;
      outputHeight = config.output.default_height;
      totalFrames = config.output.default_frames;
      frameDuration = config.output.default_frame_duration_ms;
      opencodeModel = config.opencode.model;
      syncFrameArrays(totalFrames);
      if (config.load_warning) {
        configError = config.load_warning;
      } else {
        configError = null;
      }
    } catch (e) {
      configError = `配置加载失败: ${e}`;
    }
  }

  function clearLayers() {
    layers = [];
  }

  return {
    get name() { return name; },
    set name(v) { name = v; },
    get outputWidth() { return outputWidth; },
    set outputWidth(v) { outputWidth = v; },
    get outputHeight() { return outputHeight; },
    set outputHeight(v) { outputHeight = v; },
    get totalFrames() { return totalFrames; },
    set totalFrames(v) { setTotalFrames(v); },
    get frameDuration() { return frameDuration; },
    set frameDuration(v) { frameDuration = v; },
    get outputFormat() { return outputFormat; },
    set outputFormat(v) { outputFormat = v; },
    get solarTerm() { return solarTerm; },
    set solarTerm(v) { solarTerm = v; },
    get issueNumber() { return issueNumber; },
    set issueNumber(v) { issueNumber = v; },
    get userRequest() { return userRequest; },
    set userRequest(v) { userRequest = v; },
    get opencodeModel() { return opencodeModel; },
    set opencodeModel(v) { opencodeModel = v; },
    get designPurposes() { return designPurposes; },
    set designPurposes(v) { designPurposes = v; },
    get exporting() { return exporting; },
    set exporting(v) { exporting = v; },
    get configError() { return configError; },
    get layers() { return layers; },

    addLayer,
    removeLayer,
    removeLayersByAssetId,
    updateLayer,
    moveLayerUp,
    moveLayerDown,
    syncFrameArrays,
    loadConfig,
    clearLayers,
  };
}

export const projectStore = createProjectStore();

export const ASSET_TYPE_LABELS = {
  Background: '背景',
  Text: '文字',
  Element: '元素',
  Effect: '特效',
};

export const BLEND_MODE_LABELS = {
  Normal: '正常',
  Multiply: '正片叠底',
  Screen: '滤色',
  Overlay: '叠加',
};