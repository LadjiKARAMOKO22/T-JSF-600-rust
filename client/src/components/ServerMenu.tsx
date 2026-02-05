'use client';

import { useState } from 'react';
import { Dialog } from '@headlessui/react';
import { X, PlusCircle, LogIn } from 'lucide-react';

export default function ServerMenu() {
  const [open, setOpen] = useState(false);
  const [mode, setMode] = useState<'create' | 'join' | null>(null);

  return (
    <>
      <button
        onClick={() => setOpen(true)}
        className="text-sm bg-rose-600 hover:bg-rose-700 text-white px-4 py-2 rounded-md"
      >
        + Serveur
      </button>

      <Dialog open={open} onClose={() => setOpen(false)} className="relative z-50">
        <div className="fixed inset-0 bg-black/30" aria-hidden="true" />
        <div className="fixed inset-0 flex items-center justify-center p-4">
          <Dialog.Panel className="w-full max-w-md rounded-lg bg-white dark:bg-[#1a1a1a] p-6 text-neutral-800 dark:text-white shadow-xl">
            <div className="flex justify-between items-center mb-4">
              <Dialog.Title className="text-lg font-bold">
                {mode === 'create' ? 'Créer un serveur' : mode === 'join' ? 'Rejoindre un serveur' : 'Serveur'}
              </Dialog.Title>
              <button onClick={() => setOpen(false)}>
                <X className="w-5 h-5" />
              </button>
            </div>

            {!mode && (
              <div className="flex flex-col gap-4">
                <button
                  className="flex items-center gap-2 p-3 rounded-lg border border-neutral-300 dark:border-neutral-600 hover:bg-neutral-100 dark:hover:bg-neutral-700"
                  onClick={() => setMode('create')}
                >
                  <PlusCircle className="w-5 h-5 text-rose-600" />
                  Créer un serveur
                </button>
                <button
                  className="flex items-center gap-2 p-3 rounded-lg border border-neutral-300 dark:border-neutral-600 hover:bg-neutral-100 dark:hover:bg-neutral-700"
                  onClick={() => setMode('join')}
                >
                  <LogIn className="w-5 h-5 text-rose-600" />
                  Rejoindre via un code
                </button>
              </div>
            )}

            {mode === 'create' && (
              <form className="flex flex-col gap-3">
                <label className="text-sm">Nom du serveur</label>
                <input className="px-3 py-2 rounded-md border border-neutral-300 dark:border-neutral-600 bg-transparent" />
                <button
                  type="submit"
                  className="mt-4 bg-rose-600 hover:bg-rose-700 text-white py-2 rounded-md"
                >
                  Créer
                </button>
              </form>
            )}

            {mode === 'join' && (
              <form className="flex flex-col gap-3">
                <label className="text-sm">Code d'invitation</label>
                <input className="px-3 py-2 rounded-md border border-neutral-300 dark:border-neutral-600 bg-transparent" />
                <button
                  type="submit"
                  className="mt-4 bg-rose-600 hover:bg-rose-700 text-white py-2 rounded-md"
                >
                  Rejoindre
                </button>
              </form>
            )}
          </Dialog.Panel>
        </div>
      </Dialog>
    </>
  );
}
