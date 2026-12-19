<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { ExternalLinkIcon, GitForkIcon } from '@lucide/svelte';
  import type { indexForks, Repo } from '$lib/filters';

  let { repo, index, onopen }: {
    repo: Repo;
    index: ReturnType<typeof indexForks>;
    onopen: (repo: Repo) => void;
  } = $props();

  const parent = $derived(repo.parent ? index.byName.get(repo.parent.toLowerCase()) : undefined);
  const forks = $derived(index.forks.get(repo.full_name.toLowerCase()) ?? []);
</script>

{#if repo.parent || forks.length}
  <div class="text-muted-foreground flex min-w-0 flex-wrap items-center gap-x-2 text-xs">
    <GitForkIcon class="size-3.5" aria-hidden="true" />
    {#if repo.parent}
      <span>Fork of</span>
      {#if parent}
        <button class="truncate py-1 underline underline-offset-2 hover:text-foreground" onclick={() => onopen(parent!)}>{parent.full_name}</button>
      {:else}
        <button class="flex min-w-0 items-center gap-1 py-1 underline underline-offset-2 hover:text-foreground"
          aria-label="Open {repo.parent} on GitHub" onclick={() => openUrl(`https://github.com/${repo.parent}`)}>
          <span class="truncate">{repo.parent}</span><ExternalLinkIcon class="size-3 shrink-0" />
        </button>
      {/if}
    {/if}
    {#if forks.length}
      <span>{forks.length === 1 ? 'Fork' : 'Forks'} in your list</span>
      {#each forks as fork (fork.id)}
        <button class="truncate py-1 underline underline-offset-2 hover:text-foreground" onclick={() => onopen(fork)}>{fork.full_name}</button>
      {/each}
    {/if}
  </div>
{/if}
