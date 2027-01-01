<script lang="ts">
	import type { Client, Message } from "harmon-lib";
	import { contextMenu, setActiveMenu, type MenuItem } from "$lib/components/contextMenu.svelte";
	import Markdown from "$lib/components/markdown.svelte";
	import Profile from "$lib/components/profile.svelte";
	import Fa from "svelte-fa";
	import {
		faDownload,
		faFile,
		faTrash,
		faPencil,
		faEllipsisH,
		faCopy,
		faHashtag
	} from "@fortawesome/free-solid-svg-icons";
	import { getUserColor } from "$lib/utils";

	type MessageParams = {
		client: Client;
		url: string;
		message: Message;
		onEdit?: () => void;
		onDelete?: () => void;
		onEditProfile?: () => void;
	};

	const { client, url, message, onEdit, onDelete, onEditProfile }: MessageParams = $props();

	let profilePosition = $state<{ x: number; y: number } | null>(null);
	let userColor = $derived(getUserColor(message.profile.public_key));

	const menuItems: MenuItem[] = $derived([
		...(onDelete ? [{ label: "Delete", icon: faTrash, danger: true, onSelect: onDelete }] : []),
		...(onEdit ? [{ label: "Edit", icon: faPencil, onSelect: onEdit }] : []),
		{ label: "Copy text", icon: faCopy, onSelect: onCopyContent },
		{ label: "Copy ID", icon: faHashtag, onSelect: onCopyId }
	]);

	function openProfile(event: MouseEvent) {
		event.preventDefault();
		profilePosition = { x: event.clientX + 8, y: event.clientY + 8 };
	}

	function openMenu(event: MouseEvent) {
		const position = {
			x: event.clientX,
			y: event.clientY
		};

		setActiveMenu({
			position,
			items: menuItems
		});
	}

	function onCopyId() {
		navigator.clipboard.writeText(message.id);
	}

	function onCopyContent() {
		navigator.clipboard.writeText(message.content);
	}

	function formatDate(dateString: string): string {
		const date = new Date(dateString);
		const now = new Date();

		const isToday =
			date.getDate() === now.getDate() &&
			date.getMonth() === now.getMonth() &&
			date.getFullYear() === now.getFullYear();

		if (isToday) {
			return date.toLocaleTimeString("pt-BR", {
				hour: "2-digit",
				minute: "2-digit"
			});
		}

		return date.toLocaleString("pt-BR", {
			day: "2-digit",
			month: "2-digit",
			year: "numeric",
			hour: "2-digit",
			minute: "2-digit"
		});
	}
</script>

<div
	role="listitem"
	class="group relative flex flex-row gap-3 px-4 py-1.5 transition-colors hover:bg-msg-hover"
	use:contextMenu={menuItems}
>
	<button
		type="button"
		onclick={openProfile}
		class="mt-1 flex h-10 w-10 shrink-0 cursor-pointer items-center justify-center rounded-full text-lg font-semibold text-white transition-opacity select-none hover:opacity-80"
		style="background-color: {userColor};"
	>
		{message.profile.name[0]}
	</button>
	<div
		class="absolute top-1 right-4 z-10 flex items-center justify-center gap-0.5 rounded-md border border-line bg-panel px-0.5 py-0.5 opacity-0 shadow-md shadow-black/30 transition-opacity *:cursor-pointer *:rounded-sm *:p-1 *:transition group-hover:opacity-100 *:hover:bg-hover [&_svg]:transition-transform [&>*:hover>svg]:scale-110"
	>
		{#if onEdit}
			<button class="text-ink-muted hover:text-ink" aria-label="Edit message">
				<Fa icon={faPencil} />
			</button>
		{/if}
		{#if onDelete}
			<button onclick={onDelete} class="text-danger" aria-label="Delete message">
				<Fa icon={faTrash} />
			</button>
		{/if}
		<button onclick={openMenu} class="text-ink-muted hover:text-ink" aria-label="Message actions">
			<Fa icon={faEllipsisH} />
		</button>
	</div>
	<div class="min-w-0 shrink">
		<div class="flex items-baseline gap-2">
			<button
				type="button"
				aria-haspopup="dialog"
				aria-expanded={profilePosition !== null}
				onclick={openProfile}
				class="cursor-pointer text-left font-semibold hover:underline"
				style="color: {userColor};"
			>
				{message.profile.name}
			</button>
			<p class="text-xs text-ink-faint">{formatDate(message.created_at)}</p>
		</div>
		<Markdown content={message.content} />
		<div class="flex flex-col items-start gap-2">
			{#each message.attachments as attachment}
				<div class="group relative mt-1 flex max-h-96">
					<a
						download={attachment.name}
						href={`${url}/files/${attachment.id}`}
						target="_blank"
						rel="noopener noreferrer"
						class="absolute top-2 right-2 z-10 hidden cursor-pointer rounded-md bg-pop p-1.5 text-ink shadow-md shadow-black/40 transition-colors group-hover:flex hover:text-white"
					>
						<Fa class="text-lg" icon={faDownload} />
					</a>
					{#if attachment.mime_type.startsWith("audio")}
						<audio class="h-20 rounded-lg" controls src={`${url}/files/${attachment.id}`}></audio>
					{:else if attachment.mime_type.startsWith("image")}
						<img class="h-64 rounded-lg" alt={attachment.hash} src={`${url}/files/${attachment.id}`} />
					{:else if attachment.mime_type.startsWith("video")}
						<video controls preload="metadata" class="h-64 rounded-lg" src={`${url}/files/${attachment.id}`}>
							<track kind="captions" />
						</video>
					{:else}
						<div
							class="flex items-center gap-3 rounded-lg bg-panel px-3 py-2.5 transition-colors hover:bg-hover"
						>
							<Fa class="text-2xl text-ink-muted" icon={faFile} />
							<p class="text-sm text-ink">{attachment.name}</p>
						</div>
					{/if}
				</div>
			{/each}
		</div>
	</div>
</div>

{#if profilePosition}
	<Profile
		{client}
		publicKey={message.profile.public_key}
		color={userColor}
		position={profilePosition}
		onClose={() => (profilePosition = null)}
		onEdit={() => {
			profilePosition = null;
			onEditProfile?.();
		}}
	/>
{/if}
