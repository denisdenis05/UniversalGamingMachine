import { useEffect, useState } from "react";
import {
  FocusContext,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import { Focusable } from "../../components/Focusable";
import styles from "./Settings.module.css";
const alphabet = "1234567890qwertyuiopasdfghjkl;zxcvbnm,./";
const symbols = "!@#$%^&*()_+-=[]{}|\\:<>?~`'\"";
export function PasswordKeyboard({
  name,
  onConnect,
  onBack,
}: {
  name: string;
  onConnect: (password: string) => void;
  onBack: () => void;
}) {
  const [value, setValue] = useState("");
  const [upper, setUpper] = useState(false);
  const [extra, setExtra] = useState(false);
  const [visible, setVisible] = useState(false);
  const { ref, focusKey } = useFocusable({
    focusKey: "settings-password",
    isFocusBoundary: true,
  });
  useEffect(() => {
    setFocus("password-key-0");
    const handler = (event: Event) => {
      const action = (event as CustomEvent<string>).detail;
      if (["cancel", "home", "previous", "next", "options"].includes(action)) {
        event.preventDefault();
        if (action === "cancel" || action === "home") onBack();
      }
    };
    window.addEventListener("console-action", handler);
    return () => window.removeEventListener("console-action", handler);
  }, [onBack]);
  const characters = extra
    ? symbols
    : upper
      ? alphabet.toUpperCase()
      : alphabet;
  return (
    <div className={styles.scrim}>
      <FocusContext.Provider value={focusKey}>
        <section
          ref={ref}
          className={styles.keyboardDialog}
          role="dialog"
          aria-modal="true"
          aria-labelledby="wifi-password-title"
        >
          <span className={styles.eyebrow}>WI-FI PASSWORD</span>
          <h2 id="wifi-password-title">{name}</h2>
          <output
            className={styles.password}
            aria-label={`Password, ${value.length} characters`}
          >
            {value
              ? visible
                ? value
                : "•".repeat(value.length)
              : "Enter the network password"}
          </output>
          <div className={styles.keyGrid}>
            {Array.from(characters).map((character, index) => (
              <Focusable
                key={`${extra}-${index}`}
                id={`password-key-${index}`}
                className={styles.key}
                onActivate={() =>
                  setValue((v) => (v + character).slice(0, 128))
                }
              >
                {character}
              </Focusable>
            ))}
          </div>
          <div className={styles.keyboardTools}>
            <Focusable
              id="password-shift"
              className={styles.button}
              onActivate={() => setUpper((v) => !v)}
            >
              {upper ? "Lowercase" : "Uppercase"}
            </Focusable>
            <Focusable
              id="password-symbols"
              className={styles.button}
              onActivate={() => setExtra((v) => !v)}
            >
              {extra ? "Letters" : "Symbols"}
            </Focusable>
            <Focusable
              id="password-space"
              className={styles.button}
              onActivate={() => setValue((v) => (v + " ").slice(0, 128))}
            >
              Space
            </Focusable>
            <Focusable
              id="password-delete"
              className={styles.button}
              onActivate={() => setValue((v) => v.slice(0, -1))}
            >
              Delete
            </Focusable>
            <Focusable
              id="password-show"
              className={styles.button}
              onActivate={() => setVisible((v) => !v)}
            >
              {visible ? "Hide" : "Show"}
            </Focusable>
          </div>
          <div className={styles.actions}>
            <Focusable
              id="password-connect"
              className={styles.button}
              onActivate={() => onConnect(value)}
            >
              Connect
            </Focusable>
            <Focusable
              id="password-back"
              className={styles.button}
              onActivate={onBack}
            >
              Back
            </Focusable>
          </div>
        </section>
      </FocusContext.Provider>
    </div>
  );
}
