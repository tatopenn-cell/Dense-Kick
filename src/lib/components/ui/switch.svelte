<script lang=\"ts\">
  import { cn } from '/utils';

  interface SwitchProps {
    checked: boolean;
    onCheckedChange: (checked: boolean) => void;
    class?: string;
    disabled?: boolean;
    id?: string;
  }

  let { checked, onCheckedChange, class: className, disabled = false, id } = ();
</script>

<label class={cn('inline-flex items-center gap-2 cursor-pointer', className)}>
  <input
    type=\"checkbox\"
    role=\"switch\"
    checked={checked}
    on:change={(e) => onCheckedChange(e.currentTarget.checked)}
    disabled={disabled}
    id={id}
    class=\"h-4 w-4 shrink-0 cursor-pointer appearance-none rounded-border border-input bg-transparent checked:bg-primary checked:border-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50\"
  />
  <span class=\"text-sm font-medium\">
    <slot />
  </span>
</label>
