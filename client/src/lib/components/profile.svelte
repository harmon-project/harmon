<script lang="ts">
	import type { Client, Profile, ProfileRole } from "harmon-lib";
	import { faPen, faPlus, faX } from "@fortawesome/free-solid-svg-icons";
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
		onClose,
		onEdit
	}: {
		client: Client;
		publicKey: string;
		color: string;
		position: { x: number; y: number };
		onClose: () => void;
		onEdit?: () => void;
	} = $props();

	let data = $state<{
		profile: Profile | undefined;
		roles: ProfileRole[];
	}>();
	let loading = $state(true);
	let popup = $state<HTMLDivElement>();
	let rolePicker = $state<HTMLDivElement>();
	let rolePickerPosition = $state<{ left: number; top: number; bottom: number } | null>(null);
	let width = $state(0);
	let height = $state(0);

	const isMine = $derived(publicKey === client.profile?.public_key);
	const left = $derived(Math.min(position.x, window.innerWidth - width - 8));
	const top = $derived(Math.min(position.y, window.innerHeight - height - 8));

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
			left: rect.left,
			top: rect.top,
			bottom: rect.bottom
		};
	}

	async function onRoleAdded() {
		rolePickerPosition = null;
		await get_data();
	}

	async function onRemoveRole(profileRole: ProfileRole) {
		try {
			await client.deleteProfileRole(profileRole.id);
			await get_data();
		} catch (err) {
			error(err);
			push("Failed to remove role");
		}
	}

	onMount(() => {
		get_data();
	});
</script>

<svelte:window onpointerdown={onPointerDown} />

<div
	bind:this={popup}
	bind:clientWidth={width}
	bind:clientHeight={height}
	role="dialog"
	style="left: {left}px; top: {top}px;"
	class="fixed z-50 flex max-h-[calc(100dvh-1rem)] w-72 max-w-[calc(100vw-1rem)] flex-col gap-3 overflow-y-auto rounded-xl border border-line bg-panel p-5 text-ink shadow-2xl shadow-black/50 outline-none"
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
			<h2 class="text-lg font-bold wrap-break-word">{data.profile.name}</h2>
			{#if isMine}
				<button
					type="button"
					onclick={() => onEdit?.()}
					class="flex w-full cursor-pointer items-center justify-center gap-2 rounded-lg bg-raised px-3 py-2 text-sm font-semibold text-ink transition-colors hover:bg-hover"
				>
					<Fa icon={faPen} /> Edit profile
				</button>
			{/if}
			<div class="flex flex-col gap-1 border-t border-line pt-3">
				<p class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Public key</p>
				<p class="text-xs break-all text-ink-muted select-text">
					{data.profile.public_key}
				</p>
			</div>
			<div class="flex flex-col gap-2 border-t border-line pt-3">
				<p class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Roles</p>
				<div class="flex flex-wrap items-center gap-1.5">
					{#if data.roles.length > 0}
						{#each data.roles as profileRole (profileRole.id)}
							<span class="flex items-center gap-1 rounded-md bg-hover py-1 pr-1 pl-2 text-xs text-ink">
								{profileRole.role.name}
								{#if canManageRoles}
									<button
										type="button"
										class="flex h-4 w-4 cursor-pointer items-center justify-center rounded-sm text-ink-muted transition hover:bg-canvas hover:text-ink"
										onclick={() => onRemoveRole(profileRole)}
										title="Remove role"
										aria-label="Remove role"
									>
										<Fa icon={faX} />
									</button>
								{/if}
							</span>
						{/each}
					{:else}
						<span class="text-xs text-ink-faint">No roles</span>
					{/if}
					{#if canManageRoles}
						<button
							type="button"
							class="flex h-5 w-5 shrink-0 cursor-pointer items-center justify-center rounded-sm text-ink-muted transition hover:bg-canvas hover:text-ink"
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
						anchor={rolePickerPosition}
						onAdded={onRoleAdded}
					/>
				</div>
			{/if}
		{:else}
			<p class="text-xs text-ink-faint">Profile not found.</p>
		{/if}
	{/if}
</div>
