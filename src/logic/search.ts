import { onMounted, onUnmounted, ref, watch } from "vue";

// The next page added to the list. A catalogue that answers packs the list already has (it changed
// between two pages, or it knows no pages and sent its first again) must not repeat them, and one
// that sent nothing new has no more to give.
export function addPage<T extends { project_id: string }>(known: T[], found: T[], more: boolean): { hits: T[]; more: boolean } {
  const ids = new Set(known.map((h) => h.project_id));
  const fresh = found.filter((h) => !ids.has(h.project_id));
  return { hits: [...known, ...fresh], more: more && fresh.length > 0 };
}
import type { CommandError, ModHit, ModSearch } from "../api";

// A search field's list: asks again 300 ms after typing stops, and a slow answer never replaces a newer one.
export function useSearch(fetch: (query: string, offset: number) => Promise<ModSearch>) {
  const query = ref("");
  const hits = ref<ModHit[]>([]);
  const more = ref(false);
  const loading = ref(false);
  const failure = ref<CommandError | null>(null);
  let latest = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function load(offset = 0) {
    clearTimeout(timer);
    const mine = ++latest;
    loading.value = true;
    failure.value = null;
    if (!offset) hits.value = [];
    try {
      const found = await fetch(query.value.trim(), offset);
      if (mine !== latest) return;
      ({ hits: hits.value, more: more.value } = addPage(offset ? hits.value : [], found.hits, found.more));
    } catch (e) {
      if (mine === latest) failure.value = e as CommandError;
    } finally {
      if (mine === latest) loading.value = false;
    }
  }

  watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(() => load(), 300);
  });
  // An element bound to `end` asks for the next page when it scrolls into view.
  const end = ref<HTMLElement | null>(null);
  const nearEnd = new IntersectionObserver(([entry]) => {
    if (entry.isIntersecting && more.value && !loading.value && !failure.value) void load(hits.value.length);
  });
  watch(end, (now, before) => {
    if (before) nearEnd.unobserve(before);
    if (now) nearEnd.observe(now);
  });

  onMounted(() => load());
  onUnmounted(() => {
    clearTimeout(timer);
    nearEnd.disconnect();
  });
  return { query, hits, more, loading, failure, load, end };
}
