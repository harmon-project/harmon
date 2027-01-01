<script lang="ts">
	import type { Client, Profile, ProfileRole } from "harmon-lib";
	import { faPlus } from "@fortawesome/free-solid-svg-icons";
	import { error } from "$lib/log";
	import { onMount } from "svelte";
	import { push } from "$lib/components/toast.svelte";
	import RolePicker from "$lib/components/rolePicker.svelte";
	import Loading from "$lib/components/loading.svelte";
	import Fa from "svelte-fa";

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

	let data = $state<{
		profile: Profile | undefined;
		roles: ProfileRole[];
	}>();
	let loading = $state(true);
	let popup = $state<HTMLDivElement>();
	let rolePicker = $state<HTMLDivElement>();
	let rolePickerPosition = $state<{ x: number; y: number } | null>(null);

	const canManageRoles = $derived(client.globalPermissions.includes("MANAGE_ROLES"));

	function onPointerDown(event: PointerEvent) {
		const target = event.target as Node;

		if (!popup?.contains(target) && !rolePicker?.contains(target)) {
			onClose();
		}
	}

	async function get_data() {
		try {
			loading = true;

			const profile = await client.getProfile(publicKey);
			const roles = await client.listProfileRoles(publicKey);

			data = { profile, roles };
		} catch (err) {
			error(err);
			push("Failed to load profile data");
		} finally {
			loading = false;
		}
	}

	function onRolePickerClick(event: MouseEvent) {
		const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();

		rolePickerPosition = {
			x: Math.min(rect.left, window.innerWidth - 200),
			y: Math.min(rect.bottom + 4, window.innerHeight - 240)
		};
	}

	onMount(() => {
		get_data();
	});
</script>

<svelte:window onpointerdown={onPointerDown} />

<div
	bind:this={popup}
	role="dialog"
	style="left: {position.x}px; top: {position.y}px;"
	class="fixed z-50 flex max-h-[calc(100dvh-1rem)] w-72 max-w-[calc(100vw-1rem)] flex-col gap-3 overflow-y-auto rounded-md border border-gray-700 bg-gray-900 p-4 text-white shadow-lg shadow-black/50 outline-none"
>
	{#if loading}
		<Loading />
	{:else}
		{#if data?.profile}
			<div
				class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full text-2xl"
				style="background-color: {color};"
			>
				{data.profile.name[0]}
			</div>
			<h2 class="text-lg font-extrabold wrap-break-word">{data.profile.name}</h2>
			<div class="flex flex-col gap-1 border-t border-gray-700 pt-3">
				<p class="text-xs text-gray-400">Public key</p>
				<p class="text-xs break-all text-gray-300 select-text">
					{data.profile.public_key}
				</p>
			</div>
			<div class="flex flex-col gap-2 border-t border-gray-700 pt-3">
				<p class="text-xs text-gray-400">Roles</p>
				<div class="flex flex-wrap items-center gap-1.5">
					{#if data.roles.length > 0}
						{#each data.roles as profileRole}
							<span class="rounded bg-gray-800 px-2 py-1 text-xs text-gray-200">
								{profileRole.role.name}
							</span>
						{/each}
					{:else}
						<span class="text-xs text-gray-500">No roles</span>
					{/if}
					{#if canManageRoles}
						<button
							type="button"
							class="flex h-5 w-5 shrink-0 cursor-pointer items-center justify-center rounded-sm text-gray-400 transition hover:bg-gray-700 hover:text-white"
							onclick={onRolePickerClick}
							title="Add role"
							aria-label="Add role"
						>
							<Fa icon={faPlus} />
						</button>
					{/if}
				</div>
			</div>
			{#if rolePickerPosition}
				<div bind:this={rolePicker} class="contents">
					<RolePicker
						{client}
						{publicKey}
						profileRoles={data!.roles}
						position={rolePickerPosition}
						onAdded={get_data}
					/>
				</div>
			{/if}
		{:else}
			<p class="text-xs text-gray-500">Profile not found.</p>
		{/if}
	{/if}
</div>
