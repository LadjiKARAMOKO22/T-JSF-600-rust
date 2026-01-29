export default function Home() {
  return (
    <main className="min-h-screen bg-slate-950 text-slate-100 flex items-center justify-center">
      <div className="p-8 rounded-2xl bg-slate-900/60 border border-slate-800">
        <h1 className="text-3xl font-bold">RTC Front — J1 OK</h1>
        <p className="mt-2 text-slate-300">Next.js + Tailwind sont opérationnels.</p>
        <button className="mt-6 px-4 py-2 rounded-lg bg-indigo-600 hover:bg-indigo-500">
          Test Tailwind
        </button>
      </div>
    </main>
  );
}
