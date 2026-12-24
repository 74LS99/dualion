<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { t } from '../../lib/i18n/index.svelte';
  import { locPath } from '../../lib/paths';
  import { app } from '../../lib/state/app.svelte';
  import { settings } from '../../lib/state/settings.svelte';
  import Modal from './Modal.svelte';

  let { close, mode = 'manage' }: { close: (r: null) => void; mode?: 'manage' | 'pick' } = $props();

  function move(i: number, d: number) {
    const list = [...settings.hotlist];
    const j = i + d;
    if (j < 0 || j >= list.length) return;
    [list[i], list[j]] = [list[j], list[i]];
    settings.hotlist = list;
  }

  function remove(i: number) {
    settings.hotlist = settings.hotlist.filter((_, k) => k !== i);
  }

  function go(i: number) {
    void app.panel.navigate(settings.hotlist[i].location);
    close(null);
  }
</script>

<Modal title={t('cmd.hotlist')} width={560} onclose={() => close(null)}>
  {#if !settings.hotlist.length}
    <p class="muted">{t('place.noFavorites')}</p>
  {/if}
  <div class="list" class:pick-list={mode === 'pick'}>
    {#each settings.hotlist as h, i (i)}
      {#if mode === 'pick'}
        <button class="pick ellipsis" title={locPath(h.location)} onclick={() => go(i)}>{h.name}</button>
      {:else}
        <div class="item">
          <input class="input name" bind:value={settings.hotlist[i].name} />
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
    grid-template-columns: 150px 1fr auto auto auto;
    gap: 6px;
    align-items: center;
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
  .pick:focus-visible {
    background: var(--bg-hover);
    border-color: var(--accent);
    outline: none;
  }
</style>
