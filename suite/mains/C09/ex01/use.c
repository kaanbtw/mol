#include <stdio.h>
int ft_strlen(char *s);
int ft_strcmp(char *a, char *b);
int main(void){
    printf("%d %d\n", ft_strlen(""), ft_strcmp("ab", "ac") < 0);
    return 0;
}
