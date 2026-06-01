// Asset store — manages imported assets and their associated layers
import { projectStore } from './project.svelte.js';

function createAssetStore() {
  let assets = $state({});
  let selectedAssetId = $state(null);

  function addAsset(asset) {
    assets[asset.id] = {
      ...asset,
      module: asset.module || 'element',
    };
  }

  function removeAsset(id) {
    delete assets[id];
    projectStore.removeLayersByAssetId(id);
    if (selectedAssetId === id) {
      selectedAssetId = null;
    }
  }

  function getAsset(id) {
    return assets[id] || null;
  }

  function clear() {
    assets = {};
    selectedAssetId = null;
  }

  return {
    get assets() { return assets; },
    get selectedAssetId() { return selectedAssetId; },
    set selectedAssetId(v) { selectedAssetId = v; },
    addAsset,
    removeAsset,
    getAsset,
    clear,
  };
}

export const assetStore = createAssetStore();