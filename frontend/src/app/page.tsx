"use client";
import { useState } from "react";
export default function Home() {
  const [recording, setRecording] = useState(false);
  const [videos] = useState([
    { id: "1", title: "Demo Recording", duration: "2:34", created_at: "2024-01-15" },
    { id: "2", title: "Product Walkthrough", duration: "5:12", created_at: "2024-01-14" },
  ]);
  const toggleRecord = async () => {
    if (!recording) {
      await fetch("/api/record", { method: "POST" });
    }
    setRecording(!recording);
  };
  return (
    <main className="min-h-screen bg-gradient-to-br from-rose-900 via-black to-orange-900 text-white p-8">
      <div className="max-w-4xl mx-auto">
        <h1 className="text-5xl font-bold mb-4 bg-gradient-to-r from-rose-400 to-orange-400 bg-clip-text text-transparent">loom</h1>
        <p className="text-xl text-gray-300 mb-8">Record quick screen videos</p>
        <div className="bg-white/10 backdrop-blur-lg rounded-2xl p-8 mb-8 text-center">
          <button onClick={toggleRecord}
            className={`w-32 h-32 rounded-full text-2xl font-bold transition-all ${recording ? "bg-red-600 animate-pulse scale-110" : "bg-gradient-to-r from-rose-600 to-orange-600 hover:scale-105"}`}>
            {recording ? "Stop" : "Record"}
          </button>
          <p className="mt-4 text-gray-400">{recording ? "Recording in progress..." : "Click to start recording"}</p>
        </div>
        <h2 className="text-2xl font-semibold mb-4">Recent Videos</h2>
        <div className="space-y-3">
          {videos.map((v) => (
            <div key={v.id} className="bg-white/10 backdrop-blur rounded-xl p-4 flex items-center justify-between">
              <div className="flex items-center gap-4">
                <div className="w-16 h-10 bg-white/20 rounded flex items-center justify-center">▶</div>
                <div><p className="font-semibold">{v.title}</p><p className="text-sm text-gray-400">{v.duration} · {v.created_at}</p></div>
              </div>
            </div>
          ))}
        </div>
      </div>
    </main>
  );
}