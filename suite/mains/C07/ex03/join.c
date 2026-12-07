#include <stdio.h>
#include <stdlib.h>
char *ft_strjoin(int size, char **strs, char *sep);
int main(void){
    char *a[] = {"ab", "cd", "ef"};
    char *b[] = {"", ""};
    char *s = ft_strjoin(3, a, ",");
    char *z = ft_strjoin(0, a, ",");
    char *o = ft_strjoin(1, a, "x");
    char *e = ft_strjoin(2, b, "-");
    printf("%s\n[%s]\n%s\n[%s]\n", s, z, o, e);
    free(s); free(z); free(o); free(e);
    return 0;
}
