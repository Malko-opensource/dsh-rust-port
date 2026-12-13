import { contentFrame } from "./content.js";
import { FrameFailureError } from "./errors.js";
export function createMediaPresenter(element, failure, submitted) {
    const video = element.ownerDocument.createElement('video');
    Object.assign(video.style, { position: 'absolute', left: '0', top: '0', width: '100%', height: '100%', objectFit: 'fill', pointerEvents: 'none' });
    video.setAttribute('aria-hidden', 'true');
    const container = element.ownerDocument.createElement('div');
    Object.assign(container.style, { position: 'absolute', inset: '0', overflow: 'hidden', borderRadius: 'inherit', pointerEvents: 'none', zIndex: '-1' });
    container.setAttribute('aria-hidden', 'true');
    const Generator = globalThis.MediaStreamTrackGenerator;
    if (Generator === undefined)
        throw new FrameFailureError('presentation', 'Video presentation requires MediaStreamTrackGenerator.');
    const track = new Generator({ kind: 'video' });
    const writer = track.writable.getWriter();
    let disposed = false;
    video.autoplay = true;
    video.muted = true;
    video.playsInline = true;
    const dispose = () => {
        if (disposed)
            return;
        disposed = true;
        track.stop();
        video.pause();
        video.srcObject = null;
        container.remove();
        void writer.abort().catch((error) => { console.error('Frame video writer teardown failed', error); });
    };
    const resume = () => {
        if (!video.paused || !video.isConnected)
            return;
        void video.play().catch((error) => {
            if (!disposed && !(error instanceof DOMException && error.name === 'AbortError'))
                failure(new FrameFailureError('presentation', error instanceof Error ? error.message : String(error)));
        });
    };
    try {
        video.srcObject = new MediaStream([track]);
        container.append(video);
        element.prepend(container);
        resume();
    }
    catch (error) {
        dispose();
        throw error;
    }
    let content;
    let submittedWindow;
    const place = () => {
        const window = submittedWindow ?? content?.windows.at(-1);
        const frame = window === undefined || content === undefined ? undefined : contentFrame(window, content.view);
        video.style.width = frame === undefined ? '100%' : `${frame.width}px`;
        video.style.height = frame === undefined ? '100%' : `${frame.height}px`;
        video.style.transform = frame === undefined ? '' : `translate(${frame.x}px, ${frame.y}px)`;
        video.style.objectFit = frame === undefined ? 'fill' : 'contain';
        video.style.objectPosition = 'top left';
    };
    return {
        get submittedWindow() { return submittedWindow; },
        resume,
        setContent(next) {
            content = next;
            if (next === undefined)
                submittedWindow = undefined;
            place();
        },
        async present({ image, metadata }) {
            const window = content?.windows.find(candidate => candidate.generation === metadata.generation);
            const copy = image.clone();
            try {
                await writer.write(copy);
                if (!disposed) {
                    submittedWindow = content === undefined ? undefined : window;
                    place();
                    submitted(metadata.generation);
                }
            }
            catch (error) {
                if (!disposed)
                    throw error;
            }
            finally {
                copy.close();
            }
        },
        dispose,
    };
}
