<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import type { CustomCommand } from '../../lib/customCommands';
  import { t } from '../../lib/i18n/index.svelte';
  import { settings } from '../../lib/state/settings.svelte';

  let selectedId = $state<string | null>(settings.customCommands[0]?.id ?? null);
  const cmd = $derived(settings.customCommands.find((c) => c.id === selectedId) ?? null);

  function add() {
    const id = crypto.randomUUID();
    const item: CustomCommand = { id, name: t('custom.newName'), command: '', info: '', silent: false };
    settings.customCommands = [...settings.customCommands, item];
    selectedId = id;
  }

  function remove(id: string) {
    settings.customCommands = settings.customCommands.filter((c) => c.id !== id);
    if (selectedId === id) selectedId = settings.customCommands[0]?.id ?? null;
  }
</script>

<div class="commands">
  <small class="muted">{t('custom.hint')}</small>
  <div class="cols">
    <div class="list">
      {#each settings.customCommands as c (c.id)}
        <button class="item" class:on={c.id === selectedId} onclick={() => (selectedId = c.id)}>
          <span class="ellipsis">{c.name.trim() || t('custom.newName')}</span>
        </button>
      {/each}
      <button class="btn add" onclick={add}><Plus size={14} /> {t('custom.add')}</button>
    </div>
    {#if cmd}
      <div class="form">
        <label class="row">
          <span>{t('custom.name')}</span>
          <input class="input" bind:value={cmd.name} spellcheck="false" />
        </label>
        <label class="row">
          <span>{t('custom.command')}</span>
          <input class="input mono" bind:value={cmd.command} spellcheck="false" />
        </label>
        <label class="row">
          <span>{t('custom.info')}</span>
          <input class="input" bind:value={cmd.info} spellcheck="false" />
        </label>
        <label class="check"><input type="checkbox" bind:checked={cmd.silent} /> {t('custom.silent')}</label>
        <small class="muted tokens">{t('custom.tokens')}</small>
        <div class="buttons">
          <span class="grow"></span>
          <button class="icon-btn" title={t('delete')} onclick={() => remove(cmd.id)}><Trash2 size={15} /></button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .commands {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .cols {
    display: grid;
    grid-template-columns: 170px 1fr;
    gap: 14px;
    align-items: start;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border: 0;
    border-radius: var(--r-m);
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .item:hover {
    background: var(--bg-hover);
  }
  .item.on {
    background: var(--accent-bg);
    color: var(--accent-text);
  }
  .add {
    margin-top: 4px;
    justify-content: center;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .row {
    display: grid;
    grid-template-columns: 120px 1fr;
    align-items: center;
    gap: 8px;
  }
  .tokens {
    font-size: 11px;
    padding-left: 128px;
  }
  .buttons {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .grow {
    flex: 1;
  }
  .mono {
    font-family: var(--font-mono);
    font-size: 12px;
  }
</style>
