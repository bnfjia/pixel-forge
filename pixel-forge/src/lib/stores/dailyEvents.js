// PixelForge - Daily events loader
// Events data stored in JSON files for easier maintenance
import eventsData from '../data/events.json';

// Re-export all events as a flat array
export const ALL_EVENTS = eventsData;

// Solar terms
export const SOLAR_TERM_DAYS = eventsData.filter(e => e.type === 'solar_term');

// Traditional holidays (lunar calendar)
export const TRADITIONAL_HOLIDAYS = eventsData.filter(e => e.type === 'lunar');

// International holidays
export const INTERNATIONAL_HOLIDAYS = eventsData.filter(e => e.type === 'holiday');

// Special commemoration days
export const SPECIAL_DAYS = eventsData.filter(e => e.type === 'special');

/**
 * Query all events for a given month/day
 * Multiple events can occur on the same day (solar term + holiday + milestone, etc.)
 */
export function getEventsForDate(month, day) {
  return ALL_EVENTS.filter(e => e.month === month && e.day === day);
}

/**
 * Get today's events (all of them)
 */
export function getTodayEvents() {
  const now = new Date();
  return getEventsForDate(now.getMonth() + 1, now.getDate());
}

/**
 * Format today's events as copyable text
 */
export function formatTodayEvents() {
  const events = getTodayEvents();
  if (events.length === 0) {
    return '今日无特殊事件';
  }
  const now = new Date();
  const dateStr = `${now.getFullYear()}年${now.getMonth() + 1}月${now.getDate()}日`;
  const lines = events.map(e => `【${e.name}】${e.desc}`);
  return `${dateStr}\n${lines.join('\n')}`;
}

/**
 * Get today's theme context for AI prompt generation
 * Combines all events into a single context string
 */
export function getTodayEventContext() {
  const events = getTodayEvents();
  if (events.length === 0) return '';
  return events.map(e => `${e.name}: ${e.desc}`).join('; ');
}

/**
 * Get today's first event name (for UI header badge)
 */
export function getTodayEventName() {
  const events = getTodayEvents();
  return events.length > 0 ? events.map(e => e.name).join(' · ') : null;
}