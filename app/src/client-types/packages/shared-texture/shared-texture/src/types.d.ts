export interface SharedTextureLease {
    frame: VideoFrame;
    metadata: unknown;
    release(): void;
}
export interface SharedTextureClientExport {
    onFrame(listener: (lease: SharedTextureLease) => void): () => void;
}
export interface SharedTextureHostExport {
    readonly dshDesktop?: {
        readonly textures?: SharedTextureClientExport;
    };
}
