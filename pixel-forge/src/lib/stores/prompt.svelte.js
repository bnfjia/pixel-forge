// PixelForge - Prompt store (Svelte 5 runes)

export { getTodayEvents, formatTodayEvents, getTodayEventContext, getTodayEventName } from './dailyEvents.js';

class PromptStore {
  generatedPrompts = $state(null);
  sceneDescription = $state(null);
  error = $state(null);
  promptTab = $state('background');
}

export const promptStore = new PromptStore();