import { mount } from "svelte";
import App from "./App.svelte";
import { initializeTheme } from "./lib/theme.svelte";
import "./app.css";

initializeTheme();

const app = mount(App, {
  target: document.getElementById("app")!,
});

export default app;
