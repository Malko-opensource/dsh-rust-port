export interface ActiveAtToken {
    prefix: string;
    query: string;
    quoted: boolean;
}
export interface FileReferenceCandidate {
    path: string;
    kind: 'file' | 'directory';
}
