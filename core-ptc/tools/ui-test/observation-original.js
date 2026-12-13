import {readFileSync} from 'node:fs';
import {root} from '../convert.mjs';
import {join} from 'node:path';
import {observationOriginal} from '../reference-observation.mjs';

const api=observationOriginal(JSON.parse(readFileSync(join(root,'upstream/translated.json'),'utf8')));
export const {Context,brandString}=api;
export const {name,apply}=api.policy;
