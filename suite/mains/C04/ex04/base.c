#include <unistd.h>
void ft_putnbr_base(int nbr, char *base);
static void nl(void){write(1, "\n", 1);}
int main(void){
    ft_putnbr_base(42, "01"); nl();
    ft_putnbr_base(-42, "01"); nl();
    ft_putnbr_base(255, "0123456789ABCDEF"); nl();
    ft_putnbr_base(0, "01"); nl();
    ft_putnbr_base(-2147483648, "0123456789"); nl();
    ft_putnbr_base(5, "0"); nl();
    ft_putnbr_base(5, "aba"); nl();
    ft_putnbr_base(5, "+1"); nl();
    ft_putnbr_base(5, "01 "); write(1, "END\n", 4);
    return 0;
}
