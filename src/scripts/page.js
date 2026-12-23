document.getElementById('theme-toggle').addEventListener('click', () => {
	const dark = document.documentElement.classList.toggle('dark');
	localStorage.setItem('theme', dark ? 'dark' : 'light');
});

for (const button of document.querySelectorAll('.share-button')) {
	button.addEventListener('click', async () => {
		if (navigator.share) {
			// Rejects when the reader closes the dialog, which is fine.
			await navigator.share({ title: document.title, url: location.href }).catch(() => {});
		} else {
			try {
				await navigator.clipboard.writeText(location.href);
				alert('URL copied to clipboard');
			} catch {
				prompt('Copy this address:', location.href);
			}
		}
	});
}
