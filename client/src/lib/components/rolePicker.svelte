<script lang="ts">
	import type { Client, ProfileRole, Role } from "harmon-lib";
	import { push } from "$lib/components/toast.svelte";
	import { error } from "$lib/log";
	import { onMount } from "svelte";
	import Loading from "$lib/components/loading.svelte";

	const {
		client,
		publicKey,
		position,
		profileRoles,
		onAdded
	}: {
		client: Client;
		publicKey: string;
		position: { x: number; y: number };
		profileRoles: ProfileRole[];
		onAdded: () => void;
	} = $props();

	let roles = $state<Role[]>([]);
	let loading = $state(true);

	const availableRoles = $derived(
		roles.filter((r) => !profileRoles.map((p) => p.role.id).includes(r.id))
	);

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
	style="left: {position.x}px; top: {position.y}px;"
	class="fixed z-50 flex max-h-56 w-48 flex-col gap-0.5 overflow-y-auto rounded-md border border-gray-700 bg-gray-900 p-1 text-white shadow-lg shadow-black/50"
>
	{#if loading}
		<Loading class="h-10" />
	{:else}
		{#each availableRoles as role (role.id)}
			<button
				type="button"
				class="flex w-full cursor-pointer items-center rounded-sm px-2 py-1.5 text-left text-xs transition hover:bg-white/10"
				onclick={() => onAddRole(role)}
			>
				<span class="truncate">{role.name}</span>
			</button>
		{:else}
			<p class="px-2 py-1 text-xs text-gray-500">No roles</p>
		{/each}
	{/if}
</div>
