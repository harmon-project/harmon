<script lang="ts">
	import { faClose } from "@fortawesome/free-solid-svg-icons";
	import Fa from "svelte-fa";

	const {
		onEdit,
		onClose,
		closable
	}: {
		onEdit?: (name: string) => void;
		onClose?: () => void;
		closable?: boolean;
	} = $props();

	let name = $state("");

	async function submit(event: SubmitEvent) {
		event.preventDefault();

		onEdit?.(name);
	}
</script>

<div class="fixed inset-0 z-30 flex items-center justify-center bg-black/60 backdrop-blur-sm">
	<form
		class="relative flex w-80 max-w-[90vw] flex-col items-center justify-center gap-4 rounded-xl border border-line bg-canvas p-5 shadow-2xl shadow-black/50"
		onsubmit={submit}
	>
		{#if closable}
			<button
				type="button"
				class="absolute top-3 right-3 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full text-ink-muted transition-colors hover:bg-hover hover:text-ink"
				onclick={onClose}
				aria-label="Close"
			>
				<Fa icon={faClose}></Fa>
			</button>
		{/if}
		<h1 class="text-lg font-semibold text-ink">Edit Profile</h1>
		<div class="flex w-full flex-col gap-2">
			<label for="username" class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Username</label>
			<input
				bind:value={name}
				id="username"
				type="text"
				class="w-full rounded-lg bg-rail px-3 py-2 text-ink ring-1 ring-line transition outline-none placeholder:text-ink-faint focus:ring-2 focus:ring-accent"
			/>
		</div>
		<button
			type="submit"
			class="w-full cursor-pointer rounded-lg bg-accent p-2.5 font-semibold text-white transition-colors hover:bg-accent-hover"
		>
			Save
		</button>
	</form>
</div>
