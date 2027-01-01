<script lang="ts">
	import { getInfo, type GetInfoResponse } from "harmon-lib/http";
	import { faX } from "@fortawesome/free-solid-svg-icons";
	import Loading from "./loading.svelte";
	import Fa from "svelte-fa";
	import { DNSClient } from "harmon-lib/pkdns";

	let url = $state("");
	let publicKey = $state("");
	let serverInfo: GetInfoResponse | undefined = $state();

	const { onServerAdd, onClose } = $props();

	async function updateInfo(publicKey: string) {
		try {
			const dnsClient = new DNSClient();
			const urlEntry = await dnsClient.resolveUrl(`https://${publicKey}`);

			if (!urlEntry) return;

			url = urlEntry;
			serverInfo = await getInfo(url);
		} catch {
			serverInfo = undefined;
		}
	}

	function submit() {
		onServerAdd(publicKey);
	}

	$effect(() => {
		updateInfo(publicKey ?? "");
	});
</script>

<div class="fixed inset-0 z-10 flex items-center justify-center bg-black/60 backdrop-blur-sm">
	<form
		class="relative flex w-80 max-w-[90vw] flex-col items-center gap-4 rounded-xl border border-line bg-canvas p-5 shadow-2xl shadow-black/50"
		onsubmit={(event) => {
			event.preventDefault();
			submit();
		}}
	>
		<button
			class="absolute top-3 right-3 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full text-ink-muted transition-colors hover:bg-hover hover:text-ink"
			type="button"
			onclick={onClose}
			aria-label="Close"
		>
			<Fa icon={faX}></Fa>
		</button>
		{#if serverInfo}
			<div class="flex h-44 w-44 flex-col items-center justify-center gap-2">
				<img class="h-32 w-32 rounded-2xl object-cover shadow-lg shadow-black/30" src={`${url}/icon`} alt="icon" />
				<h1 class="h-6 max-w-full truncate text-ink">{serverInfo?.title}</h1>
			</div>
		{:else}
			<Loading class="h-44 w-44" />
		{/if}
		<input
			bind:value={publicKey}
			class="w-full rounded-lg bg-rail px-3 py-2 text-center text-ink ring-1 ring-line transition outline-none placeholder:text-ink-faint focus:ring-2 focus:ring-accent"
			placeholder="PublicKey"
		/>
		<button
			type="submit"
			disabled={serverInfo == undefined}
			class="w-full cursor-pointer rounded-lg bg-accent p-2.5 font-semibold text-white transition-colors hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-40"
		>
			Add
		</button>
	</form>
</div>
