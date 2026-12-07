#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_push_strs(int size, char **strs);
int main(void){
    char *s[] = {"a", "b", "c"};
    t_list *h = ft_list_push_strs(3, s);
    t_list *n;
    printf("%s %s %s\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    while (h) { n = h->next; free(h); h = n; }
    return 0;
}
