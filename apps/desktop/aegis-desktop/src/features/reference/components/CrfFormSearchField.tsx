import { InputAdornment, TextField } from "@aegis/ui/mui";
import { Search as SearchIcon } from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";

export interface CrfFormSearchFieldProps {
  value: string;
  onChange: (value: string) => void;
}

/**
 * Search field for a list of CRF forms. Matches the form's code and
 * its name. Pure controlled component — the page owns the value and
 * the debounce that feeds the filter.
 */
export function CrfFormSearchField({
  value,
  onChange,
}: CrfFormSearchFieldProps) {
  const { t } = useI18n();
  return (
    <TextField
      size="small"
      placeholder={t("reference.crf.search.label")}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      slotProps={{
        input: {
          startAdornment: (
            <InputAdornment position="start">
              <SearchIcon fontSize="small" />
            </InputAdornment>
          ),
        },
      }}
      sx={{ minWidth: 320 }}
    />
  );
}
