<script lang="ts">
	import type { Client } from "harmon-lib";
	import Loading from "$lib/components/loading.svelte";

	const {
		client,
		publicKey,
		color,
		position,
		onClose
	}: {
		client: Client;
		publicKey: string;
		color: string;
		position: { x: number; y: number };
		onClose: () => void;
	} = $props();

	let popup = $state<HTMLDivElement>();
	let data = get_data();

	function onPointerDown(event: PointerEvent) {
		if (!popup?.contains(event.target as Node)) {
			onClose();
		}
	}

	async function get_data() {
		const profile = await client.getProfile(publicKey);
		const roles = await client.listProfileRoles(publicKey);

		return { profile, roles };
	}
</script>

<svelte:window onpointerdown={onPointerDown} />

<div
	bind:this={popup}
	role="dialog"
	style="left: {position.x}px; top: {position.y}px;"
	class="fixed z-50 flex max-h-[calc(100dvh-1rem)] w-72 max-w-[calc(100vw-1rem)] flex-col gap-3 overflow-y-auto rounded-md border border-gray-700 bg-gray-900 p-4 text-white shadow-lg shadow-black/50 outline-none"
>
	{#await data}
		<Loading />
	{:then { profile, roles }}
		{#if profile}
			<div
				class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full text-2xl"
				style="background-color: {color};"
			>
				{profile.name[0]}
			</div>
			<h2 class="text-lg font-extrabold wrap-break-word">{profile.name}</h2>
			<div class="flex flex-col gap-1 border-t border-gray-700 pt-3">
				<p class="text-xs text-gray-400">Public key</p>
				<p class="text-xs break-all text-gray-300 select-text">{profile.public_key}</p>
			</div>
			<div class="flex flex-col gap-2 border-t border-gray-700 pt-3">
				<p class="text-xs text-gray-400">Roles</p>
				{#if roles.length > 0}
					<ul class="flex flex-wrap gap-1.5">
						{#each roles as profileRole}
							<li class="rounded bg-gray-800 px-2 py-1 text-xs text-gray-200">
								{profileRole.role.name}
							</li>
						{/each}
					</ul>
				{:else}
					<p class="text-xs text-gray-500">No roles</p>
				{/if}
			</div>
		{:else}
			<p class="text-xs text-gray-500">Profile not found.</p>
		{/if}
	{/await}
</div>
