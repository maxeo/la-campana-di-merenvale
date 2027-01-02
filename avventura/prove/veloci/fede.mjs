// Le prove di pagina-fede.mjs senza browser. Qui non ci sono misure né punti da guardare: il simbolo che si spegne lo vede solo la prova nel browser.
import * as A from './aiuti.mjs';
import { proveFede } from '../pagina-fede.mjs';
const { 'fede|il simbolo sull’abito si spegne davvero': _, ...prove } = proveFede({ ...A, foto: async () => {}, storia: A.vera(), difetti: [], DIFETTI: '[]', schermoVero: false });
export default prove;
