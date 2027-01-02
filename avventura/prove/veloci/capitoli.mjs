// Le prove di pagina-capitoli.mjs senza browser.
import * as A from './aiuti.mjs';
import { proveCapitoli } from '../pagina-capitoli.mjs';
export default proveCapitoli({ ...A, foto: async () => {}, guarda: async () => {} });
