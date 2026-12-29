import {createRoot} from 'react-dom/client';
import App, {restoreWorkbook} from './App.tsx';
import './index.css';

const root = createRoot(document.getElementById('root')!);
restoreWorkbook().then(initial => root.render(<App initial={initial} />))
  .catch(error => root.render(<main className="p-8" role="alert">
    <h1 className="font-bold">Could not restore your workbook</h1>
    <p>The editor stopped to protect your data. Check workbook.json and previous.json in the app data folder.</p>
    <p>{String(error)}</p>
  </main>));
