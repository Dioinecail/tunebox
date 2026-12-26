import { mount } from "svelte";
import "@fontsource-variable/archivo/wdth.css";
// For the listener's name. Each one is only read once something is written in it.
import "@fontsource-variable/fredoka/index.css";
import "@fontsource-variable/grenze-gotisch/index.css";
import "@fontsource-variable/museomoderno/index.css";
import "@fontsource-variable/orbitron/index.css";
import "@fontsource-variable/pixelify-sans/index.css";
import "@fontsource-variable/playfair-display/index.css";
import "@fontsource/bangers/latin.css";
import "@fontsource/bangers/latin-ext.css";
import "@fontsource/cherry-bomb-one/latin.css";
import "@fontsource/cherry-bomb-one/latin-ext.css";
import "@fontsource/permanent-marker/latin.css";
import "./themes.css";
import "./app.css";
import App from "./App.svelte";

mount(App, { target: document.getElementById("app")! });
