<!-- The card at the bottom of the sidebar that offers a downloaded update.
     The Rust side decides when it shows (`offer` in src-tauri/src/updates.rs).
     Later hides it until the app starts again; Skip This Version hides it
     until a newer version comes out. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText, onEvent, openLink } from "../lib/api";
  import { row } from "../lib/motion";
  import type { AppUpdate } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { shown = $bindable(false) }: { shown?: boolean } = $props();

  let update = $state<AppUpdate | null>(null);
  let installing = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    shown = !!update?.offer;
  });

  async function install() {
    installing = true;
    error = null;
    try {
      await api.installUpdate();
    } catch (e) {
      error = errorText(e);
    } finally {
      installing = false;
    }
  }

  async function answer(how: "later" | "skip") {
    try {
      update = await api.answerUpdate(how);
    } catch (e) {
      console.error(errorText(e));
    }
  }

  onMount(() => {
    void api.updateStatus().then(
      (v) => (update = v),
      () => (update = null),
    );
    return onEvent<AppUpdate>("update-status", (v) => (update = v));
  });
</script>

{#if update?.offer}
  <section class="upd" aria-label="Update" transition:row>
    <p>
      PromptShelf {update.version} is ready.
      {#if update.notesUrl}
        <button class="linkish" onclick={() => openLink(update!.notesUrl!)}>What’s new</button>
      {/if}
    </p>
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    <button class="btn sm primary" disabled={installing} onclick={install}>
      <Icon name="sync" small />{installing ? "Installing…" : "Restart to Update"}
    </button>
    <div class="more">
      <button onclick={() => answer("later")}>Later</button>
      <button onclick={() => answer("skip")}>Skip This Version</button>
    </div>
  </section>
{/if}

<style>
  .upd {
    margin: 10px 0 8px;
    padding: 9px 10px 8px;
    border-radius: 9px;
    background: var(--group);
    box-shadow: inset 0 0 0 0.5px var(--edge);
    display: flex;
    flex-direction: column;
    gap: 7px;
    flex: none;
  }
  p {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.4;
    color: var(--ink2);
    text-wrap: pretty;
  }
  .err {
    color: var(--warn-ink);
  }
  .linkish {
    font-size: inherit;
  }
  .btn {
    justify-content: center;
  }
  .more {
    display: flex;
    justify-content: space-between;
    gap: 6px;
  }
  .more button {
    font-size: 11px;
    color: var(--ink2);
    padding: 1px 2px;
    border-radius: 4px;
  }
  .more button:hover {
    color: var(--ink);
  }
</style>
