#include <stdio.h>
int ft_str_is_printable(char *str);
int main(void){
    char s[3];
    s[0] = 'a'; s[1] = 10; s[2] = 0;
    printf("%d\n", ft_str_is_printable(s));
    s[1] = 127;
    printf("%d\n", ft_str_is_printable(s));
    return 0;
}
