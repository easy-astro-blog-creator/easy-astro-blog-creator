{
	let wasConnected = false;
	const listen = () => {
		const events = new EventSource('/_reload');
		events.onopen = () => {
			if (wasConnected) location.reload();
			wasConnected = true;
		};
		events.onmessage = () => location.reload();
		events.onerror = () => {
			events.close();
			setTimeout(listen, 500);
		};
	};
	listen();
}
