{
	// Only a choice made with the button is stored, otherwise the page follows the reader's system.
	let chosen;
	try {
		chosen = localStorage.getItem('theme');
	} catch {
		// Some readers don't allow pages to store anything.
	}
	const dark = chosen ? chosen === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
	document.documentElement.classList.toggle('dark', dark);
}
