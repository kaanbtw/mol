#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_reverse(t_list **begin);
int main(void){
    t_list *h = 0;
    ft_list_reverse(&h);
    printf("%d\n", h == 0);
    h = mk("a", 0);
    ft_list_reverse(&h);
    printf("%s %d\n", (char *)h->data, h->next == 0);
    fr(h);
    h = mk("a", mk("b", 0));
    ft_list_reverse(&h);
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
