import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  type ButtonHTMLAttributes,
  type ReactNode,
} from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

type ConfirmDeleteButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  children: ReactNode;
  onConfirm: () => void;
  variant?: "destructive" | "outline" | "ghost";
  size?: "default" | "sm" | "lg" | "icon";
};

export const ConfirmDeleteButton = forwardRef<
  HTMLButtonElement,
  ConfirmDeleteButtonProps
>(function ConfirmDeleteButton(
  { children, onConfirm, className, disabled, onClick, ...props },
  ref,
) {
  const { t } = useTranslation();
  const [armed, setArmed] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const buttonRef = useRef<HTMLButtonElement | null>(null);
  useImperativeHandle(ref, () => buttonRef.current as HTMLButtonElement);

  const disarm = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    setArmed(false);
  };

  useEffect(() => {
    if (!armed) return;
    const onPointerDown = (event: PointerEvent) => {
      if (!buttonRef.current?.contains(event.target as Node)) disarm();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") disarm();
    };
    document.addEventListener("pointerdown", onPointerDown, true);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown, true);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [armed]);

  useEffect(
    () => () => {
      if (timer.current) clearTimeout(timer.current);
    },
    [],
  );

  return (
    <Button
      {...props}
      ref={buttonRef}
      disabled={disabled}
      aria-label={
        armed
          ? t("common.confirmDeleteArmed", { defaultValue: "再次点击删除" })
          : props["aria-label"]
      }
      title={
        armed
          ? t("common.confirmDeleteArmed", { defaultValue: "再次点击删除" })
          : props.title
      }
      className={cn(
        className,
        armed &&
          "!bg-red-700 !text-white hover:!bg-red-800 dark:!bg-red-800 dark:hover:!bg-red-900",
      )}
      onClick={(event: React.MouseEvent<HTMLButtonElement>) => {
        onClick?.(event);
        if (disabled) return;
        if (armed) {
          disarm();
          onConfirm();
          return;
        }
        setArmed(true);
        timer.current = setTimeout(disarm, 3000);
      }}
    >
      {children}
    </Button>
  );
});
ConfirmDeleteButton.displayName = "ConfirmDeleteButton";
