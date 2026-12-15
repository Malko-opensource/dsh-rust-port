import {harnessPath} from './error-classes.mjs';

const persistence='packages/session/session-persistence-sqlite/src/persistence.ts';
const sessionErrors='packages/session/session-persistence/src/errors.ts';
const selected={path:persistence,owner:'SqliteSessionPersistence'};
export const sessionErrorSites=[
  {...selected,name:'invalid_marker',method:'readMarker',classOwner:harnessPath,error:'HarnessError',code:'SESSION_STORAGE_CORRUPT'},
  {...selected,name:'changed_database',method:'readMarker',classOwner:harnessPath,error:'HarnessError',code:'SESSION_STORAGE_IDENTITY'},
  {...selected,name:'missing_database',method:'selected',classOwner:harnessPath,error:'HarnessError',code:'SESSION_STORAGE_MISSING'},
  {...selected,name:'missing_session',method:'selected',classOwner:sessionErrors,error:'SessionPersistenceNotFoundError'},
  {...selected,name:'missing_listed_session',method:'list',classOwner:harnessPath,error:'HarnessError',code:'SESSION_STORAGE_MISSING'},
  {path:'packages/session/session-persistence-sqlite/src/sqlite.ts',owner:'SqliteStore',method:'assertRoutingDatabase',name:'orphaned_database',classOwner:harnessPath,error:'HarnessError',code:'SESSION_STORAGE_MISSING'},
  {path:'packages/session/session-persistence-jsonl/src/index.ts',owner:'JsonlSessionPersistence',method:'requireStoredLog',name:'missing_jsonl',classOwner:sessionErrors,error:'SessionPersistenceNotFoundError'},
];
