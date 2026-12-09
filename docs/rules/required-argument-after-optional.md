# required-argument-after-optional (S331)
This rule is unstable and in [preview](../preview.md). The `--preview` flag is required for use.

## What it does
Checks for required dummy arguments that follow an `optional` dummy argument
in a function or subroutine signature.

## Why is this bad?
When a caller omits an optional argument, any required arguments that
follow it must be passed by keyword. Once a call uses a keyword argument,
all subsequent arguments must use keywords. Placing optional arguments
last lets callers pass all required arguments positionally.

## Example
```f90
subroutine show_values(first_arg, second_arg, third_arg)
  integer, intent(in) :: first_arg, third_arg
  integer, intent(in), optional :: second_arg

  print *, first_arg, third_arg
  if (present(second_arg)) print *, second_arg
end subroutine show_values
```

Place the optional argument last.
```f90
subroutine show_values(first_arg, third_arg, second_arg)
  integer, intent(in) :: first_arg, third_arg
  integer, intent(in), optional :: second_arg

  print *, first_arg, third_arg
  if (present(second_arg)) print *, second_arg
end subroutine show_values
```
