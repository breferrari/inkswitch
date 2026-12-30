// The rules say a reason without a capital letter and without a full stop, for the command line.
export const sentence = (text) => `${text[0].toUpperCase()}${text.slice(1).replace(/\.+$/, "")}.`;
