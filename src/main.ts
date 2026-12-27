import '@fontsource-variable/inter/wght.css';
import '@fontsource-variable/rubik/wght.css';
import './styles.css';
import { mount } from 'svelte';
import App from './App.svelte';

export default mount(App, { target: document.getElementById('app')! });
