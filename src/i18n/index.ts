import type { Language } from "../types";
import { en } from "./en";
import { ru, type Messages } from "./ru";

/** Components take the texts from `useText`. */
export const texts: Record<Language, Messages> = { ru, en };

/** Each language is named in itself, so that anyone can find their own. */
export const languageNames: Record<Language, string> = { ru: "Русский", en: "English" };

/** For the time before the settings are read. */
export const systemLanguage: Language = navigator.language.startsWith("ru") ? "ru" : "en";
