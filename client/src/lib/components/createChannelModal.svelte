<script lang="ts">
	import type { ChannelType } from "harmon-lib";
	import { faClose, faHashtag, faVolume } from "@fortawesome/free-solid-svg-icons";
	import Fa from "svelte-fa";

	const {
		onCreate,
		onClose
	}: {
		onCreate: (name: string, type: ChannelType) => Promise<void> | void;
		onClose: () => void;
	} = $props();

	let name = $state("");
	let type = $state<ChannelType>("Text");

	const trimmedName = $derived(name.trim());
	const canSubmit = $derived(trimmedName.length > 0);

	function submit(event: SubmitEvent) {
		event.preventDefault();

		if (!canSubmit) return;

		onCreate(trimmedName, type);
	}
</script>

<div class="fixed inset-0 z-30 flex items-center justify-center backdrop-blur-xs">
	<form
		class="relative flex w-80 max-w-[90vw] flex-col gap-4 rounded-md border border-gray-800 bg-gray-900 p-4"
		onsubmit={submit}
	>
		<button
			type="button"
			class="absolute top-4 right-4 cursor-pointer text-white"
			onclick={onClose}
			aria-label="Close"
		>
			<Fa icon={faClose} />
		</button>
		<h1 class="text-lg text-white">Create Channel</h1>
		<div class="flex flex-col gap-2">
			<label for="channel-name" class="text-white">Name</label>
			<input
				bind:value={name}
				id="channel-name"
				type="text"
				maxlength="100"
				placeholder="new-channel"
				class="rounded-md bg-gray-800 p-2 text-white"
			/>
		</div>
		<div class="flex flex-col gap-2">
			<span class="text-white">Type</span>
			<div class="flex gap-2">
				<button
					type="button"
					onclick={() => (type = "Text")}
					class={`flex flex-1 cursor-pointer items-center justify-center gap-2 rounded-md border p-2 transition ${
						type === "Text"
							? "border-blue-500 bg-gray-800 text-white"
							: "border-gray-700 bg-gray-800/50 text-gray-400 hover:bg-gray-800"
					}`}
				>
					<Fa icon={faHashtag} /> Text
				</button>
				<button
					type="button"
					onclick={() => (type = "Voice")}
					class={`flex flex-1 cursor-pointer items-center justify-center gap-2 rounded-md border p-2 transition ${
						type === "Voice"
							? "border-blue-500 bg-gray-800 text-white"
							: "border-gray-700 bg-gray-800/50 text-gray-400 hover:bg-gray-800"
					}`}
				>
					<Fa icon={faVolume} /> Voice
				</button>
			</div>
		</div>
		<button
			type="submit"
			disabled={!canSubmit}
			class="w-full cursor-pointer rounded-md bg-gray-800 p-2 text-white disabled:cursor-not-allowed disabled:opacity-50"
		>
			Create
		</button>
	</form>
</div>
