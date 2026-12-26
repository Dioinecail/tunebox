// The page has no Soulgem behind it, so asking it for something always fails.
// The app's own code is ready for that and shows what it can.
export const commands = new Proxy({} as Record<string, () => Promise<never>>, {
  get: () => () => Promise.reject(new Error("Only the app can do that"))
});
