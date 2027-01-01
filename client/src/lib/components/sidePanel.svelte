<script lang="ts">
	import type { Writable } from "svelte/store";
	import ServerIcon from "./serverIcon.svelte";

	const {
		onAddServer,
		servers,
		currentServer
	}: {
		onAddServer: () => void;
		servers: Writable<string[]>;
		currentServer: Writable<string | undefined>;
	} = $props();
</script>

<aside class="flex w-16 shrink-0 flex-col bg-rail">
	<div class="flex w-full grow flex-col items-center gap-2 py-2">
		{#each $servers as publicKey}
			<ServerIcon
				active={$currentServer === publicKey}
				onClick={() => {
					currentServer.set(publicKey);
				}}
				onRemove={() => {
					servers.update((serverList) => serverList.filter((server) => server !== publicKey));
					if ($currentServer === publicKey) currentServer.set(undefined);
				}}
				{publicKey}
			/>
		{/each}
	</div>
	<div class="flex w-full justify-center p-2">
		<button
			onclick={onAddServer}
			title="Add server"
			aria-label="Add server"
			class="flex h-12 w-12 cursor-pointer items-center justify-center rounded-xl bg-raised text-2xl text-ink-muted transition-colors hover:bg-success hover:text-white"
		>
			+
		</button>
	</div>
</aside>
