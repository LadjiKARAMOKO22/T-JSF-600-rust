import Link from "next/link";
import { servers, channels } from "../data/mock";
import { ServersBar } from "../components/ServersBar";

export default function ServersPage() {
  const firstServer = servers[0];
  const ch = channels.filter((c) => c.serverId === firstServer.id);

  return (
    <div className="min-h-screen flex bg-slate-950">
      <ServersBar servers={servers} />

      <main className="flex-1 flex">
        <div className="w-64 bg-slate-900 border-r border-slate-800 p-4">
          <div className="text-slate-100 font-semibold">Servers</div>
          <div className="mt-3 space-y-2">
            {servers.map((s) => (
              <Link
                key={s.id}
                href={`/chat/${s.id}`}
                className="block px-3 py-2 rounded-lg bg-slate-800/50 hover:bg-slate-800 text-slate-200"
              >
                {s.name}
              </Link>
            ))}
          </div>
        </div>

        <div className="flex-1 p-6 text-slate-200">
          <h1 className="text-2xl font-bold">Maquette RTC</h1>
          <p className="mt-2 text-slate-400">
            Clique un serveur à gauche → tu vas sur /chat/:id
          </p>

          <div className="mt-6 p-4 rounded-xl border border-slate-800 bg-slate-900/40">
            <div className="text-slate-100 font-semibold">Channels (placeholder)</div>
            <ul className="mt-2 text-slate-300 list-disc list-inside">
              {ch.map((c) => (
                <li key={c.id}># {c.name}</li>
              ))}
            </ul>
          </div>
        </div>
      </main>
    </div>
  );
}
