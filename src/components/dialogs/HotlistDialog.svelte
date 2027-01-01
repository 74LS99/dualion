<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { hotlistIndexForKey, normalizeHotlistKey } from '../../lib/hotlist';
  import { t } from '../../lib/i18n/index.svelte';
  import { locPath } from '../../lib/paths';
  import { app } from '../../lib/state/app.svelte';
  import { settings } from '../../lib/state/settings.svelte';
  import Modal from './Modal.svelte';

  let { close, mode = 'manage' }: { close: (r: null) => void; mode?: 'manage' | 'pick' } = $props();

  let sel = $state(0);
  let listEl = $state<HTMLDivElement>();

  function move(i: number, d: number) {
    const list = [...settings.hotlist];
    const j = i + d;
    if (j < 0 || j >= list.length) return;
    [list[i], list[j]] = [list[j], list[i]];
    settings.hotlist = list;
  }

  function remove(i: number) {
    settings.hotlist = settings.hotlist.filter((_, k) => k !== i);
    sel = Math.min(sel, Math.max(0, settings.hotlist.length - 1));
  }

  function go(i: number) {
    const item = settings.hotlist[i];
    if (!item) return;
    void app.panel.navigate(item.location);
    close(null);
  }

  function select(i: number, focus = true) {
    const len = settings.hotlist.length;
    if (!len) return;
    sel = Math.max(0, Math.min(len - 1, i));
    if (focus) {
      const button = listEl?.querySelectorAll<HTMLButtonElement>('.pick')[sel];
      button?.focus();
      button?.scrollIntoView({ block: 'nearest' });
    }
  }

  function pickKey(e: KeyboardEvent) {
    if (mode !== 'pick' || e.ctrlKey || e.metaKey || e.altKey) return;
    const len = settings.hotlist.length;
    if (!len) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      select(sel + 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      select(sel - 1);
    } else if (e.key === 'Home') {
      e.preventDefault();
      select(0);
    } else if (e.key === 'End') {
      e.preventDefault();
      select(len - 1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      go(sel);
    } else {
      const i = hotlistIndexForKey(settings.hotlist, e.key);
      if (i >= 0) {
        e.preventDefault();
        go(i);
      }
    }
  }

  function setKey(i: number, raw: string) {
    const key = normalizeHotlistKey(raw);
    const list = settings.hotlist.map((h) => ({ ...h }));
    if (key) {
      // A shortcut belongs to only one favorite; the latest assignment wins.
      for (let j = 0; j < list.length; j++) {
        if (j !== i && normalizeHotlistKey(list[j].key ?? '') === key) delete list[j].key;
      }
      list[i].key = key;
    } else {
      delete list[i].key;
    }
    settings.hotlist = list;
    return key;
  }
</script>

<Modal title={t('cmd.hotlist')} width={620} fit={mode === 'pick'} onclose={() => close(null)} onkey={pickKey}>
  {#if !settings.hotlist.length}
    <p class="muted">{t('place.noFavorites')}</p>
  {/if}
  {#if mode === 'manage' && settings.hotlist.length}
    <p class="muted hint">{t('hotlist.keyHint')}</p>
  {/if}
  <div class="list" class:pick-list={mode === 'pick'} bind:this={listEl}>
    {#each settings.hotlist as h, i (i)}
      {#if mode === 'pick'}
        <button
          class="pick ellipsis"
          class:sel={i === sel}
          title={locPath(h.location)}
          onpointerenter={() => (sel = i)}
          onclick={() => go(i)}
        >
          {h.name}{#if h.key}<span class="shortcut">({h.key})</span>{/if}
        </button>
      {:else}
        <div class="item">
          <input class="input name" bind:value={settings.hotlist[i].name} />
          <input
            class="input key"
            value={h.key ?? ''}
            maxlength="1"
            spellcheck="false"
            autocomplete="off"
            placeholder={t('hotlist.key')}
            title={t('hotlist.keyHint')}
            aria-label={t('hotlist.key')}
            oninput={(e) => (e.currentTarget.value = setKey(i, e.currentTarget.value))}
          />
          <button class="path ellipsis" title={locPath(h.location)} onclick={() => go(i)}>{locPath(h.location)}</button>
          <button class="icon-btn" title={t('jobs.up')} onclick={() => move(i, -1)}><ArrowUp size={14} /></button>
          <button class="icon-btn" title={t('jobs.down')} onclick={() => move(i, 1)}><ArrowDown size={14} /></button>
          <button class="icon-btn" title={t('remove')} onclick={() => remove(i)}><Trash2 size={14} /></button>
        </div>
      {/if}
    {/each}
  </div>
  {#snippet footer()}
    {#if mode === 'pick'}
      <button class="btn" onclick={() => close(null)}>{t('cancel')}</button>
    {:else}
      <button class="btn primary b-primary" onclick={() => close(null)}>{t('close')}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .list {
    display: grid;
    gap: 6px;
  }
  .item {
    display: grid;
    grid-template-columns: 150px 46px 1fr auto auto auto;
    gap: 6px;
    align-items: center;
  }
  .key {
    width: 46px;
    padding-inline: 6px;
    text-align: center;
  }
  .hint {
    margin: -2px 0 10px;
    font-size: 12px;
  }
  .path {
    border: none;
    background: transparent;
    text-align: left;
    color: var(--accent-text);
    min-width: 0;
  }
  .pick-list {
    gap: 2px;
  }
  .pick {
    display: block;
    width: 100%;
    padding: 3px 8px;
    border: 1px solid transparent;
    border-radius: var(--r-s);
    background: transparent;
    text-align: left;
    font-weight: normal;
    min-width: 0;
  }
  .pick:hover,
  .pick:focus-visible,
  .pick.sel {
    background: var(--bg-hover);
    border-color: var(--accent);
    outline: none;
  }
  .shortcut {
    margin-left: 5px;
    color: var(--fg-muted);
  }
</style>
