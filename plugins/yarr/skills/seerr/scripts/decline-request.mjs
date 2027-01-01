import { seerrFetch, printJson, toInt } from './lib.mjs';

const id = toInt(process.argv[2], { name: 'request id' });
if (id === undefined) {
  process.stderr.write('Usage: node decline-request.mjs <request-id>\n');
  process.exit(2);
}

const result = await seerrFetch(`/request/${id}/decline`, { method: 'POST' });
printJson(result);
