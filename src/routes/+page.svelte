<script lang=\"ts\">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { Card, CardContent, CardHeader, CardTitle } from '/components/ui/card';
  import { Button } from '/components/ui/button';
  import { Slider } from '/components/ui/slider';
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '/components/ui/select';
  import { Switch } from '/components/ui/switch';
  import { Tabs, TabsContent, TabsList, TabsTrigger } from '/components/ui/tabs';
  import { Separator } from '/components/ui/separator';
  import { Label } from '/components/ui/label';
  import { cn } from '/utils';

  // Plugin parameter types
  interface KickParams {
    pitch_start: number;
    pitch_drop: number;
    pitch_decay: number;
    attack: number;
    decay: number;
    release: number;
    filter_freq: number;
    filter_q: number;
    filter_env_amt: number;
    noise_mix: number;
    noise_decay: number;
    noise_type: 'white' | 'pink';
    drive: number;
    output_gain: number;
    safety_enabled: boolean;
    preset: string;
  }

  // Preset definitions
  const presets: Record<string, Partial<KickParams>> = {
    '808': { pitch_start: 60, pitch_drop: 36, pitch_decay: 50, attack: 0.5, decay: 800, release: 100, filter_freq: 150, filter_q: 0.7, filter_env_amt: 0.3, noise_mix: 0, drive: 6, output_gain: -3 },
    '909': { pitch_start: 110, pitch_drop: 24, pitch_decay: 8, attack: 0.1, decay: 250, release: 30, filter_freq: 3000, filter_q: 2.5, filter_env_amt: 0.6, noise_mix: 0.15, noise_decay: 80, noise_type: 'white', drive: 3, output_gain: -2 },
    'Acoustic': { pitch_start: 80, pitch_drop: 12, pitch_decay: 30, attack: 3, decay: 400, release: 80, filter_freq: 800, filter_q: 1.0, filter_env_amt: 0.4, noise_mix: 0.05, noise_decay: 200, noise_type: 'pink', drive: 0, output_gain: -1 },
    'Hard': { pitch_start: 120, pitch_drop: 30, pitch_decay: 5, attack: 0.05, decay: 150, release: 20, filter_freq: 4000, filter_q: 3.0, filter_env_amt: 0.8, noise_mix: 0.2, noise_decay: 50, noise_type: 'white', drive: 12, output_gain: -6 },
    'Soft': { pitch_start: 50, pitch_drop: 18, pitch_decay: 80, attack: 5, decay: 600, release: 150, filter_freq: 400, filter_q: 0.5, filter_env_amt: 0.2, noise_mix: 0, drive: -3, output_gain: 0 },
    'Long': { pitch_start: 55, pitch_drop: 24, pitch_decay: 200, attack: 2, decay: 1500, release: 300, filter_freq: 600, filter_q: 0.8, filter_env_amt: 0.3, noise_mix: 0.03, noise_decay: 500, noise_type: 'pink', drive: 0, output_gain: -2 },
    'Clicky': { pitch_start: 150, pitch_drop: 18, pitch_decay: 3, attack: 0.01, decay: 80, release: 10, filter_freq: 6000, filter_q: 4.0, filter_env_amt: 0.9, noise_mix: 0.3, noise_decay: 30, noise_type: 'white', drive: 6, output_gain: -4 },
    'Sub': { pitch_start: 35, pitch_drop: 12, pitch_decay: 100, attack: 1, decay: 1000, release: 200, filter_freq: 100, filter_q: 0.5, filter_env_amt: 0.1, noise_mix: 0, drive: 0, output_gain: 0 }
  };

  let params = <KickParams>({
    pitch_start: 110,
    pitch_drop: 24,
    pitch_decay: 8,
    attack: 1,
    decay: 300,
    release: 50,
    filter_freq: 2000,
    filter_q: 1.0,
    filter_env_amt: 0.5,
    noise_mix: 0.1,
    noise_decay: 100,
    noise_type: 'white',
    drive: 0,
    output_gain: 0,
    safety_enabled: true,
    preset: '909'
  });

  let isConnected = (false);
  let safetyStatus = ({ health: 'nominal', clipped: 0, anomalies: 0 });
  let audioLevel = (0);
  let unlistenSafety: (() => void) | null = null;
  let unlistenLevel: (() => void) | null = null;

  async function connect() {
    try {
      await invoke('connect_plugin');
      isConnected = true;
      
      unlistenSafety = await listen('safety-status', (event) => {
        safetyStatus = event.payload;
      });
      
      unlistenLevel = await listen('audio-level', (event) => {
        audioLevel = event.payload;
      });
    } catch (error) {
      console.error('Failed to connect:', error);
      alert('Failed to connect to plugin: ' + error);
    }
  }

  function disconnect() {
    unlistenSafety?.();
    unlistenLevel?.();
    isConnected = false;
  }

  function applyPreset(name: string) {
    const preset = presets[name];
    if (preset) {
      params = { ...params, ...preset, preset: name };
      invoke('set_params', { params });
    }
  }

  function updateParam<K extends keyof KickParams>(key: K, value: KickParams[K]) {
    params = { ...params, [key]: value };
    invoke('set_param', { key, value });
  }

  function triggerKick() {
    invoke('trigger_kick', { velocity: 1.0 });
  }

  onMount(() => {
    connect();
  });

  onDestroy(() => {
    disconnect();
  });
</script>

<div class=\"min-h-screen bg-background p-4\">
  <div class=\"max-w-5xl mx-auto space-y-4\">
    <!-- Header -->
    <header class=\"flex items-center justify-between mb-6\">
      <div>
        <h1 class=\"text-3xl font-bold text-foreground\">DenseKick</h1>
        <p class=\"text-muted-foreground\">Kick Drum Synthesizer · Dense-Armor Safety</p>
      </div>
      <div class=\"flex items-center gap-4\">
        <div class=\"flex items-center gap-2 px-3 py-1 rounded-full bg-card border\">
          <span class={cn(
            'w-2 h-2 rounded-full',
            safetyStatus.health === 'nominal' && 'bg-green-500',
            safetyStatus.health === 'drifting' && 'bg-yellow-500',
            safetyStatus.health === 'degraded' && 'bg-red-500',
            safetyStatus.health === 'warming_up' && 'bg-blue-500'
          )}></span>
          <span class=\"text-sm font-mono\">{safetyStatus.health}</span>
        </div>
        <Button variant={isConnected ? 'destructive' : 'default'} on:click={isConnected ? disconnect : connect}>
          {isConnected ? 'Disconnect' : 'Connect'}
        </Button>
      </div>
    </header>

    <!-- Main Content -->
    <div class=\"grid gap-4 lg:grid-cols-[280px_1fr_280px] gap-4\">
      <!-- Left Panel - Presets & Pitch -->
      <aside class=\"space-y-4\">
        <Card>
          <CardHeader>
            <CardTitle class=\"text-lg\">Presets</CardTitle>
          </CardHeader>
          <CardContent class=\"space-y-2\">
            <Select value={params.preset} onValueChange={applyPreset}>
              <SelectTrigger class=\"w-full\">
                <SelectValue placeholder=\"Select preset\" />
              </SelectTrigger>
              <SelectContent>
                {#each Object.keys(presets) as name}
                  <SelectItem value={name}>{name}</SelectItem>
                {/each}
              </SelectContent>
            </Select>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle class=\"text-lg\">Pitch</CardTitle>
          </CardHeader>
          <CardContent class=\"space-y-4\">
            <div>
              <Label>Start Frequency (Hz)</Label>
              <Slider
                min={20}
                max={200}
                step={1}
                value={params.pitch_start}
                onValueChange={(v) => updateParam('pitch_start', v)}
                class=\"mt-2\"
              />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.pitch_start} Hz</p>
            </div>
            <div>
              <Label>Pitch Drop (semitones)</Label>
              <Slider
                min={0}
                max={48}
                step={1}
                value={params.pitch_drop}
                onValueChange={(v) => updateParam('pitch_drop', v)}
                class=\"mt-2\"
              />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.pitch_drop} st</p>
            </div>
            <div>
              <Label>Pitch Decay (ms)</Label>
              <Slider
                min={1}
                max={500}
                step={1}
                value={params.pitch_decay}
                onValueChange={(v) => updateParam('pitch_decay', v)}
                class=\"mt-2\"
              />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.pitch_decay} ms</p>
            </div>
          </CardContent>
        </Card>
      </aside>

      <!-- Center - Main Controls & Visualization -->
      <main class=\"space-y-4\">
        <!-- Amp Envelope & Trigger -->
        <Card>
          <CardHeader class=\"flex flex-row items-center justify-between\">
            <CardTitle class=\"text-lg\">Amp Envelope</CardTitle>
            <Button on:click={triggerKick} class=\"w-20 h-10 text-lg\" size=\"default\">
              🎵 Kick
            </Button>
          </CardHeader>
          <CardContent class=\"space-y-4\">
            <div class=\"grid grid-cols-3 gap-4\">
              <div>
                <Label>Attack (ms)</Label>
                <Slider min={0.01} max={20} step={0.1} value={params.attack} onValueChange={(v) => updateParam('attack', v)} class=\"mt-2\" />
                <p class=\"text-sm text-muted-foreground mt-1\">{params.attack} ms</p>
              </div>
              <div>
                <Label>Decay (ms)</Label>
                <Slider min={20} max={2000} step={10} value={params.decay} onValueChange={(v) => updateParam('decay', v)} class=\"mt-2\" />
                <p class=\"text-sm text-muted-foreground mt-1\">{params.decay} ms</p>
              </div>
              <div>
                <Label>Release (ms)</Label>
                <Slider min={5} max={500} step={5} value={params.release} onValueChange={(v) => updateParam('release', v)} class=\"mt-2\" />
                <p class=\"text-sm text-muted-foreground mt-1\">{params.release} ms</p>
              </div>
            </div>
            
            <!-- Audio Level Meter -->
            <div>
              <Label>Output Level</Label>
              <div class=\"relative h-6 bg-muted rounded-full overflow-hidden mt-2\">
                <div
                  class=\"h-full bg-primary transition-all duration-50 ease-out\"
                  style=\"width: {audioLevel * 100}%\"
                ></div>
              </div>
              <div class=\"flex justify-between text-xs text-muted-foreground mt-1\">
                <span>-∞ dB</span>
                <span>0 dB</span>
              </div>
            </div>
          </CardContent>
        </Card>

        <!-- Filter -->
        <Card>
          <CardHeader>
            <CardTitle class=\"text-lg\">Filter</CardTitle>
          </CardHeader>
          <CardContent class=\"space-y-4\">
            <div>
              <Label>Frequency (Hz)</Label>
              <Slider min={50} max={10000} step={10} value={params.filter_freq} onValueChange={(v) => updateParam('filter_freq', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.filter_freq} Hz</p>
            </div>
            <div>
              <Label>Q</Label>
              <Slider min={0.1} max={10} step={0.1} value={params.filter_q} onValueChange={(v) => updateParam('filter_q', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.filter_q}</p>
            </div>
            <div>
              <Label>Env Amount</Label>
              <Slider min={0} max={1} step={0.01} value={params.filter_env_amt} onValueChange={(v) => updateParam('filter_env_amt', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{Math.round(params.filter_env_amt * 100)}%</p>
            </div>
          </CardContent>
        </Card>

        <!-- Noise -->
        <Card>
          <CardHeader>
            <CardTitle class=\"text-lg\">Noise</CardTitle>
          </CardHeader>
          <CardContent class=\"space-y-4\">
            <div>
              <Label>Type</Label>
              <Select value={params.noise_type} onValueChange={(v) => updateParam('noise_type', v)} class=\"mt-2 w-full\">
                <SelectTrigger>
                  <SelectValue placeholder=\"Select noise type\" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value=\"white\">White</SelectItem>
                  <SelectItem value=\"pink\">Pink</SelectItem>
                </SelectContent>
              </Select>
            </div>
            <div>
              <Label>Mix</Label>
              <Slider min={0} max={0.5} step={0.01} value={params.noise_mix} onValueChange={(v) => updateParam('noise_mix', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{Math.round(params.noise_mix * 100)}%</p>
            </div>
            <div>
              <Label>Decay (ms)</Label>
              <Slider min={10} max={1000} step={10} value={params.noise_decay} onValueChange={(v) => updateParam('noise_decay', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.noise_decay} ms</p>
            </div>
          </CardContent>
        </Card>
      </main>

      <!-- Right Panel - Output & Safety -->
      <aside class=\"space-y-4\">
        <Card>
          <CardHeader>
            <CardTitle class=\"text-lg\">Output</CardTitle>
          </CardHeader>
          <CardContent class=\"space-y-4\">
            <div>
              <Label>Drive (dB)</Label>
              <Slider min={-24} max={24} step={1} value={params.drive} onValueChange={(v) => updateParam('drive', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.drive} dB</p>
            </div>
            <div>
              <Label>Output Gain (dB)</Label>
              <Slider min={-24} max={12} step={1} value={params.output_gain} onValueChange={(v) => updateParam('output_gain', v)} class=\"mt-2\" />
              <p class=\"text-sm text-muted-foreground mt-1\">{params.output_gain} dB</p>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle class=\"text-lg\">Safety Monitor</CardTitle>
          </CardHeader>
          <CardContent class=\"space-y-4\">
            <div class=\"flex items-center justify-between\">
              <Label>Safety Guard</Label>
              <Switch checked={params.safety_enabled} onCheckedChange={(v) => updateParam('safety_enabled', v)} />
            </div>
            <Separator />
            <div class=\"grid grid-cols-2 gap-4 text-center\">
              <div class=\"p-3 rounded-lg bg-card\">
                <p class=\"text-2xl font-mono font-bold text-green-500\">{safetyStatus.clipped}</p>
                <p class=\"text-xs text-muted-foreground\">Clipped</p>
              </div>
              <div class=\"p-3 rounded-lg bg-card\">
                <p class=\"text-2xl font-mono font-bold text-red-500\">{safetyStatus.anomalies}</p>
                <p class=\"text-xs text-muted-foreground\">Anomalies</p>
              </div>
            </div>
            <div class=\"p-3 rounded-lg bg-muted\">
              <p class=\"text-xs text-muted-foreground\">Health: {safetyStatus.health}</p>
              <div class=\"h-1 bg-muted-foreground/20 rounded-full mt-1 overflow-hidden\">
                <div
                  class=\"h-full bg-green-500 transition-all duration-300\"
                  style=\"width: {safetyStatus.health === 'nominal' ? '100%' : safetyStatus.health === 'drifting' ? '60%' : safetyStatus.health === 'degraded' ? '20%' : '30%'}\"
                ></div>
              </div>
            </div>
          </CardContent>
        </Card>
      </aside>
    </div>
  </div>
