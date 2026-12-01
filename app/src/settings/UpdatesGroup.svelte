<!-- Settings → About: the update state, Check Now or Restart to Update, and
     the switch for automatic checks. The Rust side does the work
     (src-tauri/src/updates.rs) and sends every change as `update-status`. -->
<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../components/Icon.svelte";
  import { api, errorText, onEvent, openLink } from "../lib/api";
  import { ago } from "../lib/format";
  import type { Toast } from "../lib/toast.svelte";
  import type { SettingsView, AppUpdate } from "../lib/types";

  let {
    toast,
    settings,
    onsettings,
  }: { toast: Toast; settings: SettingsView | null; onsettings: (v: SettingsView) => void } = $props();

  let update = $state<AppUpdate | null>(null);
  let installing = $state(false);

  const busy = $derived(update?.phase === "checking" || update?.phase === "downloading" || installing);

  const status = $derived.by(() => {
    if (!update) return "";
    const checked = update.checkedAt ? ` Last checked ${ago(update.checkedAt)}.` : "";
    switch (update.phase) {
      case "checking":
        return "Checking for a new version…";
      case "downloading":
        return `Downloading version ${update.version}…`;
      case "ready":
        return `Version ${update.version} is ready. The app restarts to install it.`;
      case "failed":
        return update.error ?? "The check failed.";
      case "latest":
        return `You have the newest version.${checked}`;
      default:
        return update.auto ? `PromptShelf checks every six hours.${checked}` : `Automatic checks are off.${checked}`;
    }
  });

  async function load() {
    try {
      update = await api.updateStatus();
    } catch (e) {
      toast.show(errorText(e), true);
    }
  }

  async function check() {
    try {
      update = await api.checkUpdates();
    } catch (e) {
      toast.show(errorText(e), true);
    }
  }

  async function install() {
    installing = true;
    try {
      await api.installUpdate();
    } catch (e) {
      toast.show(errorText(e), true);
    } finally {
      installing = false;
    }
  }

  async function setAuto(on: boolean) {
    if (!settings) return;
    try {
      onsettings(await api.setSettings({ ...settings.settings, checkUpdates: on }));
      await load();
    } catch (e) {
      toast.show(errorText(e), true);
    }
  }

  onMount(() => {
    void load();
    return onEvent<AppUpdate>("update-status", (v) => (update = v));
  });
</script>

{#if update}
  <div class="grp">
    <div class="fr">
      <Icon name={update.phase === "failed" ? "warn" : update.phase === "ready" ? "check" : "sync"} class="ico" />
      <span class="stack">
        <span>Updates</span>
        <span class="sub2 wrap" role="status">{status}</span>
      </span>
      <span class="val">
        {#if update.phase === "ready"}
          {#if update.notesUrl}
            <button class="btn sm" onclick={() => openLink(update!.notesUrl!)}>What’s New</button>
          {/if}
          <button class="btn sm primary" disabled={installing} onclick={install}>
            {installing ? "Installing…" : "Restart to Update"}
          </button>
        {:else}
          <button class="btn sm" disabled={busy} onclick={check}>Check Now</button>
        {/if}
      </span>
    </div>
    {#if settings}
      <div class="fr">
        <label class="chk">
          <input
            type="checkbox"
            checked={settings.settings.checkUpdates}
            onchange={(e) => void setAuto(e.currentTarget.checked)}
          />
          Check for updates automatically
        </label>
      </div>
    {/if}
  </div>
{/if}

<style>
  .wrap {
    white-space: normal;
    text-wrap: pretty;
  }
</style>
