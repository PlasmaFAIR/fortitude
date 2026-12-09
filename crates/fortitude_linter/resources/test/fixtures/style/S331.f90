subroutine show_values(first_arg, second_arg, third_arg)
  implicit none
  integer, intent(in) :: first_arg, third_arg
  integer, intent(in), optional :: second_arg
end subroutine show_values

integer function combine(Maybe_A, Second, &
                         Maybe_B, Fourth) result(total)
  implicit none
  integer, intent(in) :: maybe_a, second, maybe_b, fourth
  OpTiOnAl :: mAyBe_A, mAyBe_B
  total = second + fourth
end function combine

subroutine outer(first, second)
  implicit none
  integer, intent(in) :: first, second
contains
  subroutine inner(first, second)
    integer, intent(in), optional :: first(:)
    integer, intent(in) :: second
  end subroutine inner
end subroutine outer
