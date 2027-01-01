<script lang="ts">
	import SvelteMarkdown from "@humanspeak/svelte-markdown";

	const { content }: { content: string } = $props();
</script>

<div class="prose max-w-none wrap-break-word prose-invert prose-a:text-accent hover:prose-a:underline prose-pre:bg-rail">
	<SvelteMarkdown source={content} />
</div>
