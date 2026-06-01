// PixelForge - UI store (Svelte 5 runes)

class UIStore {
  activeTab = $state('prompt');
}

export const uiStore = new UIStore();
