import { mount } from "svelte";
import "@fontsource-variable/archivo/wdth.css";
import "./themes.css";
import "./app.css";
import App from "./App.svelte";

mount(App, { target: document.getElementById("app")! });
