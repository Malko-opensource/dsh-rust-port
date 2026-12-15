const LEAD_SECONDS = 0.03;
const INT16_RANGE = 32_768;
export function createPcmPlayer(context = new AudioContext()) {
    const playing = new Set();
    let end = 0;
    return {
        enqueue(pcm, sampleRate) {
            const view = new DataView(pcm.buffer, pcm.byteOffset, pcm.byteLength);
            const buffer = context.createBuffer(1, pcm.byteLength >> 1, sampleRate);
            const channel = buffer.getChannelData(0);
            for (let index = 0; index < channel.length; index++)
                channel[index] = view.getInt16(index * 2, true) / INT16_RANGE;
            const source = context.createBufferSource();
            source.buffer = buffer;
            source.connect(context.destination);
            const start = Math.max(end, context.currentTime + LEAD_SECONDS);
            source.start(start);
            end = start + buffer.duration;
            playing.add(source);
            source.addEventListener('ended', () => { playing.delete(source); }, { once: true });
        },
        bufferedSeconds: () => Math.max(0, end - context.currentTime),
        close() {
            for (const source of playing)
                source.stop();
            playing.clear();
            void context.close();
        },
    };
}
