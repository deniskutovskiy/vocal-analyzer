import React, { useState } from 'react';
import { StyleSheet, Text, View, Button, Platform } from 'react-native';
import { StatusBar } from 'expo-status-bar';
import { Audio } from 'expo-av';
import VocalAnalyzerCore from '@vocal-analyzer/core';

export default function App() {
  const [recording, setRecording] = useState<Audio.Recording | null>(null);
  const [status, setStatus] = useState('Idle');
  const [dspResult, setDspResult] = useState<string | null>(null);

  React.useEffect(() => {
    async function setupAudio() {
      try {
        await Audio.requestPermissionsAsync();
        await Audio.setAudioModeAsync({
          allowsRecordingIOS: true,
          playsInSilentModeIOS: true,
          staysActiveInBackground: true,
          shouldDuckAndroid: true,
          playThroughEarpieceAndroid: false,
        });
      } catch (e) {
        console.error('Failed to setup audio', e);
      }
    }
    setupAudio();
  }, []);

  const runDspTest = () => {
    try {
      // Create a mock buffer (sine wave 440Hz)
      const sampleRate = 44100;
      const length = 1024;
      const buffer = new Float32Array(length);
      for (let i = 0; i < length; i++) {
        buffer[i] = Math.sin(2 * Math.PI * 440 * i / sampleRate);
      }

      // 1. Calculate RMS
      const rms = VocalAnalyzerCore.calculateRms(buffer);

      // 2. Calculate Spectral Centroid
      const centroid = VocalAnalyzerCore.calculateSpectralCentroid(buffer, sampleRate);

      // 3. Calculate MFCC (first 5 coefficients)
      const mfcc = VocalAnalyzerCore.calculateMfcc(buffer, sampleRate, 5);

      setDspResult(
        `RMS: ${rms.toFixed(4)}\n` +
        `Centroid: ${centroid.toFixed(0)} Hz\n` +
        `MFCC[0-4]: ${mfcc.map((m: number) => m.toFixed(2)).join(', ')}`
      );
    } catch (e) {
      console.error('DSP Test failed', e);
      setDspResult('Error: ' + e);
    }
  };

  async function startRecording() {
    try {
      console.log('Starting recording..');
      const { recording } = await Audio.Recording.createAsync(
        Audio.RecordingOptionsPresets.HIGH_QUALITY
      );
      setRecording(recording);
      setStatus('Recording...');
    } catch (err) {
      console.error('Failed to start recording', err);
      setStatus('Error: ' + err);
    }
  }

  async function stopRecording() {
    try {
      console.log('Stopping recording..');
      setRecording(null);
      await recording?.stopAndUnloadAsync();
      const uri = recording?.getURI();
      console.log('Recording stopped and stored at', uri);
      setStatus('Stopped. Saved to local storage.');
    } catch (err) {
      console.error('Failed to stop recording', err);
    }
  }

  return (
    <View style={styles.container}>
      <Text style={styles.title}>Vocal Analyzer</Text>
      <Text style={styles.status}>{status}</Text>

      {dspResult && (
        <View style={styles.dspBox}>
          <Text style={styles.dspNote}>Last DSP Bridge Result:</Text>
          <Text style={styles.dspText}>{dspResult}</Text>
        </View>
      )}

      <View style={styles.buttonContainer}>
        <Button
          title={recording ? 'Stop Recording' : 'Start Recording'}
          onPress={recording ? stopRecording : startRecording}
        />
        <View style={{ height: 10 }} />
        <Button
          title="Run DSP Bridge Test"
          onPress={runDspTest}
          color="#6200EE"
        />
      </View>
      <StatusBar style="auto" />
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#fff',
    alignItems: 'center',
    justifyContent: 'center',
    padding: 20,
  },
  title: {
    fontSize: 24,
    fontWeight: 'bold',
    marginBottom: 20,
  },
  status: {
    fontSize: 16,
    color: '#666',
    marginBottom: 40,
  },
  dspBox: {
    backgroundColor: '#f5f5f5',
    padding: 15,
    borderRadius: 8,
    marginBottom: 20,
    width: '100%',
    borderWidth: 1,
    borderColor: '#e0e0e0',
  },
  dspNote: {
    fontSize: 10,
    color: '#999',
    marginBottom: 5,
    textTransform: 'uppercase',
  },
  dspText: {
    fontFamily: Platform.OS === 'ios' ? 'Courier' : 'monospace',
    fontSize: 14,
    color: '#333',
  },
  buttonContainer: {
    width: '100%',
  }
});
