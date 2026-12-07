#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

t_list *ft_list_push_strs(int size, char **strs);
int main(void){
    char *s[] = {"only", "mid", "head"};
    t_list *h = ft_list_push_strs(0, s);
    printf("%d\n", h == 0);
    h = ft_list_push_strs(1, s);
    printf("%s %d\n", (char *)h->data, h->next == 0);
    fr(h);
    h = ft_list_push_strs(3, s);
    printf("%s %s %s %d\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, h->next->next->next == 0);
    fr(h);
    return 0;
}
