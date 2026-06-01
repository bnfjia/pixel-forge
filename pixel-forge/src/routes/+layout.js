import '../app.css';

export const ssr = false;

export async function load() {
  const { projectStore } = await import('$lib/stores/project.svelte.js');
  await projectStore.loadConfig();
}