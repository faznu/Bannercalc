import { useEffect, useRef, useState } from "react";
import { quoteOrder } from "../services/pricing";
import { toAppError, type AppError } from "../services/tauri";
import type { ItemDraft } from "../types/calculator";
import type { ItemQuoteOutcome, OrderQuote } from "../types/pricing";
import { toOrderRequest } from "../utils/calculator";

const DEBOUNCE_MS = 250;

interface QuoteState {
  /** Permintaan yang menghasilkan `quote`/`error` ini (untuk menandai hasil usang). */
  requestJson: string;
  quote?: OrderQuote;
  outcomes: Map<number, ItemQuoteOutcome>;
  error?: AppError;
}

/**
 * Hitung pesanan secara real-time lewat Rust, dengan jeda singkat setelah operator berhenti
 * mengetik. Respons yang datang terlambat (dari permintaan lama) diabaikan.
 */
export function useOrderQuote(drafts: ItemDraft[]) {
  const { requests, keys } = toOrderRequest(drafts);
  const requestJson = JSON.stringify(requests);
  const keysJson = JSON.stringify(keys);
  const [state, setState] = useState<QuoteState>({ requestJson: "", outcomes: new Map() });
  const latest = useRef(0);

  useEffect(() => {
    const id = ++latest.current;
    const timer = setTimeout(() => {
      const itemKeys: number[] = JSON.parse(keysJson);
      quoteOrder(JSON.parse(requestJson))
        .then((quote) => {
          if (id !== latest.current) return;
          setState({
            requestJson,
            quote,
            outcomes: new Map(itemKeys.map((k, i) => [k, quote.items[i]])),
          });
        })
        .catch((e: unknown) => {
          if (id !== latest.current) return;
          setState({ requestJson, outcomes: new Map(), error: toAppError(e) });
        });
    }, DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [requestJson, keysJson]);

  return {
    quote: state.quote,
    outcomes: state.outcomes,
    error: state.error,
    /** true selama hasil yang tampil belum sesuai isian terbaru. */
    pending: state.requestJson !== requestJson,
  };
}
