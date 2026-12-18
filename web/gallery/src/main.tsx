import "@aeolun/forge-solid/forge.css";
import "@aeolun/forge-solid/base.css";
import "./gallery.css";
import { render } from "solid-js/web";
import { App } from "./App.tsx";
import { loadRustReport } from "./state.ts";
import { restoreChoices } from "./themes.ts";

restoreChoices();
void loadRustReport();
render(() => <App />, document.getElementById("app") as HTMLElement);
