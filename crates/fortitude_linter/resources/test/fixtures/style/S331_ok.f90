subroutine optional_suffix(required, first_optional, second_optional)
  implicit none
  integer, intent(in) :: required, second_optional
  integer, intent(in), optional :: first_optional
  optional second_optional
contains
  subroutine required_only(first_optional, required)
    implicit integer (f)
    integer, intent(in) :: required
  end subroutine required_only
end subroutine optional_suffix

integer function all_optional(a, b) result(total)
  implicit none
  integer, intent(in), optional :: a, b
  total = 0
end function all_optional
