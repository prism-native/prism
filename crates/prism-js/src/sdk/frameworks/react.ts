// Opt-in React-shaped API backed by Prism's native element and signal APIs.
export const Fragment = prism.Fragment;
export const createElement = prism.h;
export const jsx = prism.h;
export const jsxs = prism.h;

export function useState<T>(initial: T | (() => T)) {
  const value = prism.signal(typeof initial === "function" ? (initial as () => T)() : initial);
  return [value, (next: T | ((previous: T) => T)) => value.set(next)] as const;
}

export function useReducer<T>(reducer: (state: T, action: any) => T, initial: T) {
  const [state, setState] = useState(initial);
  return [state, (action: any) => setState(reducer(state(), action))] as const;
}

export function useMemo<T>(factory: () => T, _deps?: unknown[]) { return factory(); }
export function useCallback<T extends (...args: any[]) => any>(callback: T, _deps?: unknown[]) { return callback; }
export function useRef<T>(current: T) { return { current }; }
export function useEffect(effect: () => void | (() => void), _deps?: unknown[]) { return prism.effect(effect); }
export function useLayoutEffect(effect: () => void | (() => void), deps?: unknown[]) { return useEffect(effect, deps); }
export function memo<T>(component: T): T { return component; }
export function forwardRef<T>(component: T): T { return component; }

const React = { Fragment, createElement, useState, useReducer, useMemo, useCallback, useRef, useEffect, useLayoutEffect, memo, forwardRef };
export default React;
