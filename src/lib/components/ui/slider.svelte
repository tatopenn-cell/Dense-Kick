<script lang=\"ts\">
  import { cn } from '/utils';

  interface SliderProps {
    min: number;
    max: number;
    step?: number;
    value: number;
    onValueChange: (value: number) => void;
    class?: string;
    disabled?: boolean;
  }

  let { min, max, step = 1, value, onValueChange, class: className, disabled = false } = ();
</script>

<div class={cn('relative w-full', className)}>
  <input
    type=\"range\"
    min={min}
    max={max}
    step={step}
    value={value}
    on:input={(e) => onValueChange(Number(e.currentTarget.value))}
    disabled={disabled}
    class=\"w-full h-2 bg-muted rounded-full appearance-none cursor-pointer accent-primary\"
  />
</div>
