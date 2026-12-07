#include <stdio.h>
#include <stdlib.h>
char *ft_strdup(char *src);
int main(void){
    char *a = ft_strdup("hello");
    char *b = ft_strdup("");
    printf("%s\n[%s]\n", a, b);
    free(a);
    free(b);
    return 0;
}
