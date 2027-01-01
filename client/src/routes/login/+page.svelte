<script lang="ts">
	import { goto } from "$app/navigation";
	import { login } from "$lib/auth";
	import InputWords from "$lib/components/inputWords.svelte";
	import { englishWordlist as wordlist } from "harmon-lib/crypto";
	import { keygen, mnemonicToSeed, generateMnemonic } from "harmon-lib/crypto";

	const listSize = 12;

	let words = $state<string[]>([]);

	async function onSubmit() {
		const seed = await mnemonicToSeed(words);
		const { privateKey, publicKey } = keygen(seed);
		login(publicKey, privateKey);
		goto("/");
	}
</script>

<div class="flex h-dvh w-screen items-center justify-center bg-canvas p-4 text-ink">
	<div class="flex w-full max-w-md flex-col gap-6 rounded-2xl border border-line bg-panel p-8 shadow-2xl shadow-black/40">
		<div class="text-center">
			<h1 class="text-2xl font-bold">Login</h1>
			<p class="mt-1 text-sm text-ink-muted">Enter your 12-word recovery phrase</p>
		</div>
		<div class="flex flex-col gap-3">
			<InputWords {words} {wordlist} />
			<button
				type="button"
				onclick={() => {
					words = generateMnemonic();
				}}
				class="cursor-pointer rounded-lg bg-raised px-4 py-2.5 font-semibold text-ink transition-colors hover:bg-hover"
			>
				Generate
			</button>
			<button
				type="button"
				onclick={onSubmit}
				disabled={words.length < listSize}
				class="cursor-pointer rounded-lg bg-accent px-4 py-2.5 font-semibold text-white transition-colors hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-40"
			>
				Login
			</button>
		</div>
	</div>
</div>
