export function browserOpenDestination(tab) { return (url) => { tab.actions.openTab('browser', { params: { url }, revealIfOpened: false }); }; }
