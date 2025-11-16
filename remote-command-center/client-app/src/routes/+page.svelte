<script lang="ts">
  import { onMount, onDestroy } from 'svelte';

  let socket: WebSocket;
  let commandToSend = 'ls -l';
  let output = '';
  let connectionStatus = 'Disconnected';

  onMount(() => {
    socket = new WebSocket('ws://127.0.0.1:9001');

    socket.onopen = () => {
      connectionStatus = 'Connected';
      console.log('WebSocket connection opened');
    };

    socket.onmessage = (event) => {
      output = event.data;
    };

    socket.onclose = () => {
      connectionStatus = 'Disconnected';
      console.log('WebSocket connection closed');
    };

    socket.onerror = (error) => {
      console.error('WebSocket error:', error);
    };
  });

  onDestroy(() => {
    if (socket) {
      socket.close();
    }
  });

  function sendCommand() {
    if (socket && socket.readyState === WebSocket.OPEN && commandToSend) {
      socket.send(commandToSend);
    }
  }
</script>

<h1>Remote Command Executor</h1>
<p>Connection Status: {connectionStatus}</p>

<div>
  <input type="text" bind:value={commandToSend} on:keydown={(e) => e.key === 'Enter' && sendCommand()} />
  <button on:click={sendCommand}>Run</button>
</div>

<h2>Command Output</h2>
<pre>{output}</pre>
