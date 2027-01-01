<script lang="ts">
	import type { ChannelPermission, ChannelType } from "harmon-lib";
	import { faClose, faHashtag, faVolume } from "@fortawesome/free-solid-svg-icons";
	import Fa from "svelte-fa";

	const {
		onCreate,
		onClose
	}: {
		onCreate: (name: string, type: ChannelType, permissions: ChannelPermission[]) => Promise<void> | void;
		onClose: () => void;
	} = $props();

	const permissionOptions: { value: ChannelPermission; label: string }[] = [
		{ value: "READ_MESSAGES", label: "Read messages" },
		{ value: "SEND_MESSAGES", label: "Send messages" }
	];


	let name = $state("");
	let type = $state<ChannelType>("Text");
	let permissions = $state<ChannelPermission[]>([]);

	const trimmedName = $derived(name.trim());
	const canSubmit = $derived(trimmedName.length > 0);

	function togglePermission(permission: ChannelPermission) {
		permissions = permissions.includes(permission)
			? permissions.filter((p) => p !== permission)
			: [...permissions, permission];
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();

		if (!canSubmit) return;

		onCreate(trimmedName, type, permissions);
	}
</script>

<div class="fixed inset-0 z-30 flex items-center justify-center bg-black/60 backdrop-blur-sm">
	<form
		class="relative flex w-80 max-w-[90vw] flex-col gap-4 rounded-xl border border-line bg-canvas p-5 shadow-2xl shadow-black/50"
		onsubmit={submit}
	>
		<button
			type="button"
			class="absolute top-3 right-3 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full text-ink-muted transition-colors hover:bg-hover hover:text-ink"
			onclick={onClose}
			aria-label="Close"
		>
			<Fa icon={faClose} />
		</button>
		<h1 class="text-lg font-semibold text-ink">Create Channel</h1>
		<div class="flex flex-col gap-2">
			<label for="channel-name" class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Name</label>
			<input
				bind:value={name}
				id="channel-name"
				type="text"
				maxlength="100"
				placeholder="new-channel"
				class="rounded-lg bg-rail px-3 py-2 text-ink ring-1 ring-line transition outline-none placeholder:text-ink-faint focus:ring-2 focus:ring-accent"
			/>
		</div>
		<div class="flex flex-col gap-2">
			<span class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Type</span>
			<div class="flex gap-2">
				<button
					type="button"
					onclick={() => (type = "Text")}
					class={`flex flex-1 cursor-pointer items-center justify-center gap-2 rounded-lg border p-2 text-sm transition ${
						type === "Text"
							? "border-accent bg-accent/15 text-white"
							: "border-line bg-rail text-ink-muted hover:bg-hover hover:text-ink"
					}`}
				>
					<Fa icon={faHashtag} /> Text
				</button>
				<button
					type="button"
					onclick={() => (type = "Voice")}
					class={`flex flex-1 cursor-pointer items-center justify-center gap-2 rounded-lg border p-2 text-sm transition ${
						type === "Voice"
							? "border-accent bg-accent/15 text-white"
							: "border-line bg-rail text-ink-muted hover:bg-hover hover:text-ink"
					}`}
				>
					<Fa icon={faVolume} /> Voice
				</button>
			</div>
		</div>
		<div class="flex flex-col gap-2">
			<span class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Permissions</span>
			<div class="flex flex-col gap-1">
				{#each permissionOptions as option}
					{const checked = permissions.includes(option.value)}
					<label
						class={`flex cursor-pointer items-center gap-2 rounded-md border p-2 text-sm transition ${
							checked	
								? "border-accent/60 bg-accent/10 text-ink"
								: "border-line bg-rail text-ink-muted hover:bg-hover hover:text-ink"
						}`}
					>
						<input
							type="checkbox"
							checked={checked}
							onchange={() => togglePermission(option.value)}
							class="h-4 w-4 cursor-pointer accent-accent"
						/>
						<span>{option.label}</span>
					</label>
				{/each}
			</div>
		</div>
		<button
			type="submit"
			disabled={!canSubmit}
			class="w-full cursor-pointer rounded-lg bg-accent p-2.5 font-semibold text-white transition-colors hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-40"
		>
			Create
		</button>
	</form>
</div>
