import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { installNativeBehaviour } from './lib/native';

installNativeBehaviour();

const target = document.getElementById('app');
if (target) mount(App, { target });
