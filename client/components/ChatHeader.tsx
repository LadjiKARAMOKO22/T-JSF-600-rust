export function ChatHeader({ title }: { title: string }) {
  return (
    <header className="h-14 border-b border-slate-800 bg-slate-950/60 backdrop-blur flex items-center px-4">
      <div className="text-slate-100 font-semibold">{title}</div>
    </header>
  );
}
