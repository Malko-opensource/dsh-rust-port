export function searchFieldKeyDown(event, chooseFirst) {
    if (['Home', 'End', 'ArrowLeft', 'ArrowRight'].includes(event.key))
        event.stopPropagation();
    if (event.key !== 'Enter' || event.nativeEvent.isComposing || chooseFirst === undefined)
        return;
    event.preventDefault();
    chooseFirst();
}
