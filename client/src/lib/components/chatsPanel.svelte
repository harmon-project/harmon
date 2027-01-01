<script lang="ts">
	import type { Channel, Client } from "harmon-lib";
	import { useAuth } from "$lib/auth";
	import { push } from "$lib/components/toast.svelte";
	import {
		faGears,
		faHashtag,
		faMicrophone,
		faMicrophoneSlash,
		faPlus,
		faTrash,
		faVolume
	} from "@fortawesome/free-solid-svg-icons";
	import { uint8ArrayToZ32 } from "harmon-lib/utils";
	import { faChromecast } from "@fortawesome/free-brands-svg-icons";
	import { contextMenu, type MenuItem } from "$lib/components/contextMenu.svelte";
	import { getUserColor } from "$lib/utils";
	import Profile from "$lib/components/profile.svelte";
	import Fa from "svelte-fa";

	const {
		client,
		onEditProfile,
		onCreateChannel,
		onManageServer,
		onStartScreenShare,
		onStopScreenShare,
		onSetMuted
	}: {
		client: Client;
		onEditProfile?: () => void;
		onCreateChannel: () => void;
		onManageServer: () => void;
		onStartScreenShare: () => Promise<boolean>;
		onStopScreenShare: () => Promise<boolean>;
		onSetMuted: (muted: boolean) => boolean;
	} = $props();

	const auth = useAuth();
	const pubKey = uint8ArrayToZ32(auth?.publicKey!);
	const userColor = $derived(getUserColor(pubKey));

	let profilePosition = $state<{ x: number; y: number } | null>(null);
	let isScreenSharing = $state(false);
	let isMuted = $state(false);

	function onProfileClick(event: MouseEvent) {
		profilePosition = { x: event.clientX, y: event.clientY };
	}

	const manageChannels = $derived(client.globalPermissions.includes("MANAGE_CHANNELS"));
	const manageRoles = $derived(client.globalPermissions.includes("MANAGE_ROLES"));

	function onMuteClick() {
		isMuted = onSetMuted(!isMuted);
	}

	async function onScreenShareClick() {
		isScreenSharing = isScreenSharing ? await onStopScreenShare() : await onStartScreenShare();
	}

	async function selectChannel(channel: Channel) {
		if (client.currentChannel?.channel.id === channel.id) return;
		await client.joinChannel(channel.id);
	}

	async function onDeleteChannel(channelId: string) {
		await client.deleteChannel(channelId);
	}

	function copyID(channel: Channel) {
		navigator.clipboard.writeText(channel.id);
	}

	function channelListMenuItems(): MenuItem[] {
		const items: MenuItem[] = [];

		if (manageChannels) items.push({ label: "Create channel", icon: faPlus, onSelect: onCreateChannel });
		if (manageRoles) items.push({ label: "Manage server", icon: faGears, onSelect: onManageServer });

		return items;
	}

	function channelMenuItems(channel: Channel): MenuItem[] {
		const items: MenuItem[] = [
			{
				label: "Copy ID",
				icon: faHashtag,
				onSelect: () => copyID(channel)
			}
		];

		if (manageChannels)
			items.push({
				label: "Delete channel",
				icon: faTrash,
				onSelect: () => onDeleteChannel(channel.id)
			});
		if (manageRoles)
			items.push({
				label: "Manage server",
				icon: faGears,
				onSelect: onManageServer
			});

		return items;
	}

	$effect(() => {
		let _ = client.currentChannel;
		isScreenSharing = false;
		isMuted = false;
	});
</script>

<aside class="flex w-60 shrink-0 flex-col border-r border-line bg-panel">
	<div class="flex flex-col items-center justify-center gap-0.5 border-b border-line px-4 py-3 shadow-sm shadow-black/20">
		<h1 class="w-full truncate text-center font-semibold text-ink">{client.serverInfo?.title}</h1>
		<h3 class="w-full truncate text-center text-xs text-ink-muted">{client.currentChannel?.channel.name}</h3>
	</div>
	<div class="flex grow flex-col gap-0.5 overflow-y-auto p-2 text-ink-muted" use:contextMenu={channelListMenuItems}>
		{#each client.channelList as channel}
			<button
				class={`flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-left text-sm transition-colors ${
					client.currentChannel?.channel.id === channel.id ? "bg-hover text-ink" : "hover:bg-hover hover:text-ink"
				}`}
				onclick={() => selectChannel(channel)}
				use:contextMenu={() => channelMenuItems(channel)}
			>
				{#if channel.type === "Text"}
					<Fa icon={faHashtag} class="shrink-0 opacity-60" />
				{:else}
					<Fa icon={faVolume} class="shrink-0 opacity-60" />
				{/if}
				<span class="truncate">{channel.name}</span>
			</button>
		{/each}
	</div>
	<div class="flex h-16 items-center gap-2 border-t border-line px-2 py-2">
		<button
			type="button"
			onclick={onProfileClick}
			title={client.profile?.name ?? ""}
			class="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-full text-sm font-semibold text-white transition-opacity select-none hover:opacity-80"
			style="background-color: {userColor};"
		>
			{client.profile?.name?.[0] ?? "?"}
		</button>
		<div class="flex min-w-0 grow flex-col overflow-hidden">
			<button type="button" class="cursor-pointer truncate text-left" onclick={onProfileClick}>
				<p class="truncate text-sm font-semibold text-ink">{client.profile?.name}</p>
			</button>
			<button
				type="button"
				class="cursor-pointer truncate text-left"
				onclick={() => {
					navigator.clipboard.writeText(pubKey);
					push("PublicKey copied to clipboard");
				}}
			>
				<p class="truncate text-xs text-ink-faint transition-colors hover:text-ink-muted">{pubKey}</p>
			</button>
		</div>
		{#if client.currentChannel?.channel.type == "Voice"}
			<button
				class={`flex h-8 w-8 cursor-pointer items-center justify-center rounded-md transition-colors ${
					isMuted ? "bg-danger/20 text-danger hover:bg-danger/30" : "text-ink-muted hover:bg-hover hover:text-ink"
				}`}
				onclick={onMuteClick}
				title={isMuted ? "Unmute" : "Mute"}
				aria-label={isMuted ? "Unmute" : "Mute"}
			>
				{#if isMuted}
					<Fa icon={faMicrophoneSlash} />
				{:else}
					<Fa icon={faMicrophone} />
				{/if}
			</button>
			<button
				class={`flex h-8 w-8 cursor-pointer items-center justify-center rounded-md transition-colors ${
					isScreenSharing
						? "bg-accent/20 text-accent hover:bg-accent/30"
						: "text-ink-muted hover:bg-hover hover:text-ink"
				}`}
				onclick={onScreenShareClick}
				title={isScreenSharing ? "Stop screen" : "Share screen"}
				aria-label={isScreenSharing ? "Stop screen" : "Share screen"}
			>
				<Fa icon={faChromecast} />
			</button>
		{/if}
	</div>
	{#if profilePosition}
		<Profile
			{client}
			publicKey={pubKey}
			color={userColor}
			position={profilePosition}
			onClose={() => (profilePosition = null)}
			onEdit={() => {
				profilePosition = null;
				onEditProfile?.();
			}}
		/>
	{/if}
</aside>
