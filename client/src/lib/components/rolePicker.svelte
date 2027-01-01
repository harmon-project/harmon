<script lang="ts">
	import type { Client, ProfileRole, Role } from "harmon-lib";
	import { push } from "$lib/components/toast.svelte";
	import { error } from "$lib/log";
	import { onMount } from "svelte";
	import Loading from "$lib/components/loading.svelte";

	const {
		client,
		publicKey,
		anchor,
		profileRoles,
		onAdded
	}: {
		client: Client;
		publicKey: string;
		anchor: { left: number; top: number; bottom: number };
		profileRoles: ProfileRole[];
		onAdded: () => void;
	} = $props();

	let roles = $state<Role[]>([]);
	let loading = $state(true);
	let width = $state(0);
	let height = $state(0);

	const left = $derived(Math.max(8, Math.min(anchor.left, window.innerWidth - width - 8)));
	const top = $derived(
		anchor.bottom + 4 + height <= window.innerHeight - 8 ? anchor.bottom + 4 : Math.max(8, anchor.top - height - 4)
	);

	const availableRoles = $derived(roles.filter((r) => !profileRoles.map((p) => p.role.id).includes(r.id)));

	async function loadRoles() {
		try {
			roles = await client.listRoles();
		} catch (err) {
			error(err);
			push("Failed to load roles");
		} finally {
			loading = false;
		}
	}

	async function onAddRole(role: Role) {
		try {
			await client.createProfileRole(publicKey, role.id);
			onAdded();
		} catch (err) {
			error(err);
			push("Failed to add role");
		}
	}

	onMount(() => {
		loadRoles();
	});
</script>

<div
	bind:clientWidth={width}
	bind:clientHeight={height}
	style="left: {left}px; top: {top}px;"
	class="fixed z-50 flex max-h-56 w-48 flex-col gap-0.5 overflow-y-auto rounded-lg border border-line bg-rail p-1.5 text-ink shadow-2xl shadow-black/60"
>
	{#if loading}
		<Loading class="h-10" />
	{:else}
		{#each availableRoles as role (role.id)}
			<button
				type="button"
				class="flex w-full cursor-pointer items-center rounded-md px-2 py-1.5 text-left text-xs transition-colors hover:bg-hover"
				onclick={() => onAddRole(role)}
			>
				<span class="truncate">{role.name}</span>
			</button>
		{:else}
			<p class="px-2 py-1 text-xs text-ink-faint">No roles</p>
		{/each}
	{/if}
</div>
